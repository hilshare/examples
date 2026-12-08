# state-estimation-rust

This app runs the Kalman filter of [`adskalman`](https://crates.io/crates/adskalman) 0.18.0 on a
robot that drives at a steady (1, 0.5) m/s. A position reading with ±0.5 m of noise comes in every
0.1 s, and the filter tracks the position and the velocity. One check times a single predict and
update step. The other runs 200 steps, and the estimate must end within 25 cm of the true position,
(20, 10) m. The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-rust](https://github.com/hilshare/template-rust)
with three changes:

1. The package name `state-estimation-rust`, in `Cargo.toml`.
2. Two lines in `[dependencies]` of `Cargo.toml`. `nalgebra` is the version that `adskalman` uses,
   so its matrices fit:

   ```toml
   adskalman = { version = "=0.18.0", default-features = false }
   nalgebra = { version = "=0.35.0", default-features = false, features = ["libm"] }
   ```

3. The checks in `src/main.rs`.

Everything else comes from the template. Each check has a budget for each board: 1.1 × the highest
of three runs, rounded up.

## Run it

From this folder, `./build-tab.sh` builds `target/tab/state-estimation-rust.tab`
([what you need](../../README.md#build-on-your-own-machine)). In a workflow, build in one job and
upload the TAB. In a second job, download it to `tabs/` and run the action with these permissions,
as [board.yml](../../.github/workflows/board.yml) does:

```yaml
permissions:
  contents: read
  id-token: write

steps:
  - uses: hilshare/action@v1
    with:
      app: tabs/state-estimation-rust.tab
      board: all
```

To run on one board, name it, for example `board: nucleo-f411re`.
