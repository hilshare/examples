# cryptography-rust

This app runs SHA-256 and AES-128 of the RustCrypto crates `sha2` and `aes`, against FIPS test vectors and a 4096-byte buffer. The same source of `sha2` and `aes` runs on each of the five boards. The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-rust](https://github.com/hilshare/template-rust)
with three changes:

1. The package name `cryptography-rust`, in `Cargo.toml`.
2. Two lines in `[dependencies]` of `Cargo.toml`:

   ```toml
   aes = "=0.9.2"
   sha2 = { version = "=0.11.1", default-features = false }
   ```

3. The checks in `src/main.rs`.

Everything else comes from the template. Each check in `src/main.rs` has a budget for each board:
1.1 × the mean time of one run, rounded up.

## Run it

From this folder, `./build-tab.sh` builds `target/tab/cryptography-rust.tab`
([what you need](../../README.md#build-on-your-own-machine)). In a workflow, build in one job, then
run the action on the TAB in a second job with these permissions, as
[board.yml](../../.github/workflows/board.yml) does:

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
