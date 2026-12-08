# state-estimation-cpp

This app runs [TinyEKF](https://github.com/simondlevy/TinyEKF) with a linear model, so it's the
same Kalman filter as the Rust example: a robot drives at a steady (1, 0.5) m/s, a position reading
with ±0.5 m of noise comes in every 0.1 s, and the filter tracks the position and the velocity. One
check times a single predict and update step. The other runs 200 steps, and the estimate must end
within 25 cm of the true position, (20, 10) m. The times are in
[the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-cpp](https://github.com/hilshare/template-cpp)
with three changes:

1. The package name `state-estimation-cpp`, in `Makefile`.
2. TinyEKF: one `fetch` line in `fetch-dependencies.sh`, and its include path in `Makefile`:

   ```make
   override CPPFLAGS += -Ithird-party/tinyekf/src
   ```

3. The checks in `main.cc`.

Everything else comes from the template. Each check has a budget for each board: 1.1 × the highest
of three runs, rounded up.

## Run it

From this folder, run `./fetch-dependencies.sh` once, then `./build-tab.sh` builds
`build/state-estimation-cpp.tab` ([what you need](../../README.md#build-on-your-own-machine)). In a
workflow, build in one job and upload the TAB. In a second job, download it to `tabs/` and run the
action with these permissions, as [board.yml](../../.github/workflows/board.yml) does:

```yaml
permissions:
  contents: read
  id-token: write

steps:
  - uses: hilshare/action@v1
    with:
      app: tabs/state-estimation-cpp.tab
      board: all
```

To run on one board, name it, for example `board: nucleo-f411re`.
