# sensor-fusion-rust

This app runs the Madgwick filter of [`ahrs`](https://crates.io/crates/ahrs) 0.8.0 on a level turn
at 30°/s: gyro, accelerometer and magnetometer samples at 100 Hz go in, and the heading of the
board comes out. One check times a single update. The other runs 400 updates, and the heading must
end at 120°, give or take 1°. The app makes its own samples, so the run needs no data file. The
times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-rust](https://github.com/hilshare/template-rust)
with three changes:

1. The package name `sensor-fusion-rust`, in `Cargo.toml`.
2. Two lines in `[dependencies]` of `Cargo.toml`. `nalgebra` is the version that `ahrs` uses, so
   its `Vector3` fits:

   ```toml
   ahrs = { version = "=0.8.0", default-features = false, features = ["field_access"] }
   nalgebra = { version = "=0.34.2", default-features = false, features = ["libm-force"] }
   ```

3. The checks in `src/main.rs`.

Everything else comes from the template. Each check has a budget for each board: 1.1 × the highest
of three runs, rounded up.

## Run it

From this folder, `./build-tab.sh` builds `target/tab/sensor-fusion-rust.tab`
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
      app: tabs/sensor-fusion-rust.tab
      board: all
```

To run on one board, name it, for example `board: nucleo-f411re`.
