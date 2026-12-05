# HILShare examples

[![Tested on HILShare](https://img.shields.io/badge/tested_on-HILShare-2457c5)](https://hilshare.dev)
[![Board](https://github.com/hilshare/examples/actions/workflows/board.yml/badge.svg)](https://github.com/hilshare/examples/actions/workflows/board.yml)

Six small apps, three in Rust and three in C++. Every push runs all six on the five dev boards on
my desk: a Nucleo-F411RE, a Raspberry Pi Pico 2, a XIAO ESP32-C3, an nRF52840-DK and a
Nucleo-H753ZI. The same source runs on four different cores: Arm Cortex-M4, Cortex-M33 and
Cortex-M7, and the RISC-V core of the XIAO.

| Example | What it does | Rust | C++ |
|---|---|---|---|
| **With libraries** | | | |
| Sensor fusion | Gyro, accelerometer and magnetometer in, orientation out. It's what a drone's flight controller runs. | [`ahrs`](rust/sensor-fusion) | [x-io Fusion](cpp/sensor-fusion) |
| State estimation | A Kalman filter that tracks a robot's position and speed from noisy readings. | [`adskalman`](rust/state-estimation) | [TinyEKF](cpp/state-estimation) |
| **No libraries** | | | |
| Algorithms | A prime sieve, an A* path across a grid map, and a median filter, written the same way in both languages. Raw CPU speed, and Rust vs C++ head to head. | [plain Rust](rust/algorithms) | [plain C++](cpp/algorithms) |

## Try it with your own library

1. Start from [hilshare/template-rust](https://github.com/hilshare/template-rust) or
   [hilshare/template-cpp](https://github.com/hilshare/template-cpp).
2. Add your library to `board/Cargo.toml`, or its sources to `board/Makefile`.
3. Write your checks in `board/src/main.rs` or `board/main.cc`.
4. Push. The workflow builds your app once for each board, and
   [hilshare/action](https://github.com/hilshare/action) runs it on the boards.

Each example here is exactly that, and two of them bring a real library. Its README lists what it
changed from the template.

## All boards or one board

```yaml
- uses: hilshare/action@v1
  with:
    app: tabs/sensor-fusion-rust.tab
    board: all
```

`app` is the app file that the build makes, a TAB. It holds one build for each board. `board: all`
runs it on each board that it has a build for. A board name, for example `board: nucleo-f411re`, or
a list runs on those boards only. [board.yml](.github/workflows/board.yml) runs all six apps on
each push, so a push uses 30 of the 60 runs that an account has each day.

The [action README](https://github.com/hilshare/action#limits) has the limits of a run.

## Build on your own machine

You don't need this to run the examples, but it's handy for fast build checks.

- Rust: install elf2tab 0.13.0 (`cargo install elf2tab --version 0.13.0 --locked`). From the
  example's folder, run `./build-tab.sh`. The TAB is `target/tab/<name>.tab`.
- C++: install `arm-none-eabi-gcc` and `riscv64-unknown-elf-gcc` (GCC 13, as on Ubuntu 24.04),
  `unzip` and elf2tab 0.13.0. From the example's folder, run `./fetch-dependencies.sh`, then
  `./build-tab.sh`. The first build downloads newlib and libc++ for libtock-c, about 600 MB. The
  TAB is `build/<name>.tab`.

## What a run prints

This is `cryptography-rust` on a Nucleo-F411RE. The kernel prints the lines that start with `␞`
(the byte `0x1E`), and the app prints the rest:

```
␞HILSHARE_KERNEL_BOOT version=0.5.0 clock_hz=100000000
␞HILSHARE_KERNEL_APP_START name=cryptography-rust
HILSHARE_START_EXECUTION
HILSHARE_FIRMWARE=0.1.0
running sha256_abc
HILSHARE_CHECK name=sha256_abc status=PASS answer=ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad cycles=3260 us=32.60 overhead_us=15.95 samples=5 budget_us=36 stack_bytes=9184
running sha256_4096_bytes
HILSHARE_CHECK name=sha256_4096_bytes status=PASS answer=d41d438c379110c7f7b2c561b1f04f26c1b4549110791f8e022f48974280c13e cycles=191356 us=1913.56 overhead_us=15.95 samples=5 budget_us=2105 stack_bytes=9352
running aes128_fips197
HILSHARE_CHECK name=aes128_fips197 status=PASS answer=69c4e0d86a7b0430d8cdb78070b4c55a cycles=4723 us=47.23 overhead_us=15.95 samples=5 budget_us=52 stack_bytes=9184
running aes128_4096_bytes
HILSHARE_CHECK name=aes128_4096_bytes status=PASS answer=081a4afd5627e20cf06b36812c6829e9 cycles=1189444 us=11894.44 overhead_us=15.95 samples=5 budget_us=13084 stack_bytes=9184
HILSHARE_CHECKS_PASSED=4/4
HILSHARE_RESULT=PASS
␞HILSHARE_KERNEL_APP_EXIT name=cryptography-rust code=0 flash=65536 ram=32768 stack=9440 heap=0 grants=1196 syscalls=573 timeslices=0
```

Each app is a [Tock](https://github.com/tock/tock) app. Tock keeps each app in its own memory, so a
crash only stops the app.

## Made your own?

Open a pull request, or post it in
[Show and tell](https://github.com/orgs/hilshare/discussions/categories/show-and-tell).
[CONTRIBUTING.md](CONTRIBUTING.md) gives the steps.

## Licence

Apache License 2.0, in [LICENSE](LICENSE).
