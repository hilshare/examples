# sensor-fusion-cpp

This app runs the AHRS of [x-io Fusion](https://github.com/xioTechnologies/Fusion) v1.3.4, with
its default settings, on a level turn at 30°/s: gyro, accelerometer and magnetometer samples at
100 Hz go in, and the heading of the board comes out. One check times a single update. The other
runs 400 updates, and the heading must end at 120°, give or take 1°. The app makes its own samples,
so the run needs no data file. The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-cpp](https://github.com/hilshare/template-cpp)
with three changes:

1. The package name `sensor-fusion-cpp`, in `Makefile`.
2. Fusion: one `fetch` line in `fetch-dependencies.sh`, and three lines in `Makefile`. Fusion
   compares floats with `==` on purpose, so the last line turns off the libtock-c warning for that:

   ```make
   C_SRCS := third-party/fusion/Fusion/FusionAhrs.c
   override CPPFLAGS += -Ithird-party/fusion/Fusion
   override CPPFLAGS += -Wno-float-equal
   ```

3. The checks in `main.cc`.

Everything else comes from the template. Each check has a budget for each board: 1.1 × the highest
of three runs, rounded up.

## Run it

From this folder, run `./fetch-dependencies.sh` once, then `./build-tab.sh` builds
`build/sensor-fusion-cpp.tab` ([what you need](../../README.md#build-on-your-own-machine)). In a
workflow, build in one job and upload the TAB. In a second job, download it to `tabs/` and run the
action with these permissions, as [board.yml](../../.github/workflows/board.yml) does:

```yaml
permissions:
  contents: read
  id-token: write

steps:
  - uses: hilshare/action@v1
    with:
      app: tabs/sensor-fusion-cpp.tab
      board: all
```

To run on one board, name it, for example `board: nucleo-f411re`.
