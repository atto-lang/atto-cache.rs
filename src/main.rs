use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Read, Write},
    path::Path,
    process::ExitCode,
};
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn get(root: &Path, key: &str) -> Result<Vec<u8>, String> {
    if key.len() != 64
        || !key
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("invalid cache key".into());
    }
    let bytes = fs::read(root.join(key)).map_err(|e| e.to_string())?;
    if digest(&bytes) != key {
        return Err("cache digest mismatch".into());
    }
    Ok(bytes)
}

fn put(root: &Path, bytes: &[u8]) -> Result<String, String> {
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let key = digest(bytes);
    let mut temp = tempfile::NamedTempFile::new_in(root).map_err(|e| e.to_string())?;
    temp.write_all(bytes)
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    match temp.persist_noclobber(root.join(&key)) {
        Ok(_) => {}
        Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => {
            get(root, &key)?;
        }
        Err(e) => return Err(e.to_string()),
    }
    Ok(key)
}

fn run(args: &[String]) -> Result<Vec<u8>, String> {
    match args {
        [mode, root, key] if mode == "get" => get(Path::new(root), key),
        [mode] if mode == "digest" => {
            let mut bytes = Vec::new();
            io::stdin()
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            Ok(format!("{}\n", digest(&bytes)).into_bytes())
        }
        [mode, root] if mode == "put" => {
            let mut bytes = Vec::new();
            io::stdin()
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            Ok(format!("{}\n", put(Path::new(root), &bytes)?).into_bytes())
        }
        _ => Err("usage: atto-cache digest | put DIRECTORY | get DIRECTORY KEY".into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match run(&args).and_then(|bytes| io::stdout().write_all(&bytes).map_err(|e| e.to_string())) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_binary_data_and_rejects_corruption() {
        let dir = tempfile::tempdir().unwrap();
        let bytes = [0x00, 0xff, 0x81];
        let key = put(dir.path(), &bytes).unwrap();
        assert_eq!(put(dir.path(), &bytes).unwrap(), key);
        assert_eq!(get(dir.path(), &key).unwrap(), bytes);
        fs::write(dir.path().join(&key), b"corrupt").unwrap();
        assert!(get(dir.path(), &key).is_err());
        assert!(put(dir.path(), &bytes).is_err());
        assert!(get(dir.path(), "../../elsewhere").is_err());
    }
}
