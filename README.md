# Store artifacts by SHA-256 digest

Publish immutable byte blobs with an atomic no-overwrite write, or retrieve a blob after recomputing its digest. Repeated puts return the same key.

## Input

Use `digest` with bytes on stdin, `put DIRECTORY` to store stdin, or `get DIRECTORY KEY` to retrieve verified bytes.

## Run

```sh
cargo run --locked -- digest < examples/input.txt
```

Expected stdout:

```text
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

Run the tests with `cargo test --locked`.

## Current scope

The cache stores artifacts by content. Build graph invalidation, garbage collection and shared cache coordination are future work.

## Input limits

File inputs must be regular files and are limited to 16 MiB per file. Standard input is limited to 16 MiB.
