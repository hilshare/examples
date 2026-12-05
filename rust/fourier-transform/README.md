# fourier-transform-rust

This app runs a 256-point real FFT of `microfft` on a signal with two tones. The two largest bins must be the two tones. The same source of `microfft` runs on each of the five boards. The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-rust](https://github.com/hilshare/template-rust)
with three changes:

1. The package name `fourier-transform-rust`, in `Cargo.toml`.
2. One line in `[dependencies]` of `Cargo.toml`:

   ```toml
   microfft = { version = "=0.6.0", default-features = false, features = ["size-256"] }
   ```

3. The checks in `src/main.rs`.

Everything else comes from the template. Each check in `src/main.rs` has a budget for each board:
1.1 × the mean time of one run, rounded up.

## Run it

From this folder, `./build-tab.sh` builds `target/tab/fourier-transform-rust.tab`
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
      app: target/tab/fourier-transform-rust.tab
      board: all
```

To run on one board, name it, for example `board: nucleo-f411re`.
