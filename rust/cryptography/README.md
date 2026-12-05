# cryptography-rust

This app runs SHA-256 and AES-128 of the RustCrypto crates `sha2` and `aes`, against FIPS test vectors and a 4096-byte buffer. The same source of `sha2` and `aes` runs on each of the five boards.

## Changes from the template

This directory is `board/` of [hilshare/template-rust](https://github.com/hilshare/template-rust)
with three changes:

1. The package name `cryptography-rust`, in `Cargo.toml` and as `PACKAGE_NAME` in `build-tab.sh`.
2. Two lines in `[dependencies]` of `Cargo.toml`:

   ```toml
   aes = "=0.9.2"
   sha2 = { version = "=0.11.1", default-features = false }
   ```

3. The checks in `src/main.rs`.

The other files are the files of the template. Each check in `src/main.rs` has a budget for each
board: `ceil(1.1 × us)` of one run on HILShare kernel `0.4.1`, and `0.4.2` on the Nucleo-H753ZI.

## Run

`./build-tab.sh` writes `target/tab/cryptography-rust.tab`. In your own repository, run this step
after the build, in a job with these permissions:

```yaml
permissions:
  contents: read
  id-token: write

steps:
  - uses: hilshare/action@v1
    with:
      app: target/tab/cryptography-rust.tab
      board: all
```

To run on one board, name it, for example `board: nucleo-f411re`.
