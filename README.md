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

## The figures

The time of each check on each board, in microseconds, from
[one run on 2026-12-11](https://github.com/hilshare/examples/actions/runs/48804484345). Each one is
the mean of 5 timed runs after a warm-up. Want fresh numbers? Every push runs again, so
[the latest runs](https://github.com/hilshare/examples/actions/workflows/board.yml) have them.

| Example | Check | Nucleo-F411RE | Raspberry Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI |
|---|---|---:|---:|---:|---:|---:|
| **With libraries** | | | | | | |
| `sensor-fusion-rust` | `one_update` | 12.9 | 15.4 | 137 | 23.8 | 2.82 |
| `sensor-fusion-rust` | `turn_120_degrees` | 2,876 | 2,014 | 49,901 | 5,042 | 687 |
| `sensor-fusion-cpp` | `one_update` | 18.6 | 14.8 | 105 | 31.4 | 3.84 |
| `sensor-fusion-cpp` | `turn_120_degrees` | 1,905 | 1,152 | 33,415 | 3,171 | 371 |
| `state-estimation-rust` | `one_step` | 22.8 | 20.7 | 307 | 49 | 3.66 |
| `state-estimation-rust` | `track_200_steps` | 4,849 | 2,729 | 62,531 | 10,330 | 757 |
| `state-estimation-cpp` | `one_step` | 40 | 42.2 | 323 | 70.3 | 2.39 |
| `state-estimation-cpp` | `track_200_steps` | 8,250 | 5,027 | 54,586 | 14,499 | 468 |
| **No libraries** | | | | | | |
| `algorithms-rust` | `primes_below_100000` | 10,806 | 5,907 | 6,501 | 16,891 | 1,344 |
| `algorithms-rust` | `a_star_path_64x64` | 12,570 | 6,979 | 6,511 | 21,305 | 1,968 |
| `algorithms-rust` | `median_filter_1024_samples` | 1,965 | 992 | 922 | 2,911 | 410 |
| `algorithms-cpp` | `primes_below_100000` | 9,406 | 5,304 | 6,356 | 14,697 | 1,221 |
| `algorithms-cpp` | `a_star_path_64x64` | 10,015 | 5,754 | 6,292 | 15,484 | 1,633 |
| `algorithms-cpp` | `median_filter_1024_samples` | 3,388 | 2,159 | 2,090 | 5,304 | 596 |

Before you compare these with a datasheet:

- The four Arm boards do `float` math on their FPU. The XIAO has no FPU, so its float math runs in
  software, which is why it's way behind on sensor fusion and state estimation.
- Rust gets the FPU from `thumbv7em-none-eabihf` with `-C target-cpu=cortex-m4` on the F411 and the
  nRF52840-DK, from `thumbv8m.main-none-eabihf` with `-C target-cpu=cortex-m33` on the Pico 2, and
  from `-C target-cpu=cortex-m7` on the Nucleo-H753ZI,
  which does `f64` in hardware too. C++ gets it from `-mfloat-abi=softfp`, with `-mfpu=fpv5-d16` on
  the Nucleo-H753ZI, because libtock-c only ships a soft-float newlib: your own code uses the FPU,
  but `sinf` and friends still run in software.
- `turn_120_degrees` is 400 filter updates and `track_200_steps` is 200 filter steps. Divide by
  that for the time of one.
- The two sensor-fusion libraries run different filters (Madgwick in `ahrs`, x-io's own AHRS in
  Fusion), so that pair compares libraries. The two Kalman filters do the same math. Algorithms is
  the same code in both languages, so that's the clean compiler comparison: LLVM vs GCC 13 (with
  the template flags as they are: Rust uses `-O3` with LTO and fixed addresses, C++ uses `-O3`
  and `-fno-math-errno` with no `_FORTIFY_SOURCE` and position-independent code on the Arm boards).
- These are warm-cache figures. Even so, `one_update` on the Pico 2 costs 1.3 to 1.7 times more,
  compared with its share of `turn_120_degrees`, than it does on the F411. The Pico 2 runs code from
  external flash through a small cache, and a single update pays for misses that a long loop spreads
  out.
- These are real boards, so the next run gives figures that are a little different.

## Try it with your own library

1. Start from [hilshare/template-rust](https://github.com/hilshare/template-rust) or
   [hilshare/template-cpp](https://github.com/hilshare/template-cpp).
2. Add your library to `board/Cargo.toml`, or its sources to `board/Makefile`.
3. Write your checks in `board/src/main.rs` or `board/main.cc`.
4. Push. The workflow builds your app once for each board, and
   [hilshare/action](https://github.com/hilshare/action) runs it on the boards.

Each example here is exactly that, and four of them bring a real library: both sensor-fusion apps
and both state-estimation apps. Each README lists what it changed from the template.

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

The summary of each run opens with a table like this one, here from the template's one check:

![The HILShare step summary of a template run: all 5 boards passed, with the time of fibonacci on each board](https://raw.githubusercontent.com/hilshare/.github/main/profile/step-summary.png)

This is `sensor-fusion-rust` on a Nucleo-F411RE. The kernel prints the lines that start with `␞`
(the byte `0x1E`), and the app prints the rest:

```
␞HILSHARE_KERNEL_BOOT version=0.7.0 clock_hz=100000000
␞HILSHARE_KERNEL_APP_START name=sensor-fusion-rust
HILSHARE_START_EXECUTION
HILSHARE_FIRMWARE=0.1.0
running one_update
HILSHARE_CHECK name=one_update status=PASS answer=0.35729396 cycles=1333 min_cycles=1316 max_cycles=1390 us=13.33 overhead_us=0.85 samples=5 budget_us=16 stack_bytes=7496
running turn_120_degrees
HILSHARE_CHECK name=turn_120_degrees status=PASS answer=120.28586 cycles=315579 min_cycles=315575 max_cycles=315585 us=3155.79 overhead_us=0.85 samples=5 budget_us=3472 stack_bytes=7528
HILSHARE_CHECKS_PASSED=2/2
HILSHARE_RESULT=PASS
␞HILSHARE_KERNEL_APP_EXIT name=sensor-fusion-rust code=0 flash=65536 ram=32768 stack=7224 heap=0 grants=1196 syscalls=295 timeslices=0
```

Each app is a [Tock](https://github.com/tock/tock) app. Tock keeps each app in its own memory, so a
crash only stops the app.

## Made your own?

Open a pull request, or send it to
[Show and tell](https://github.com/hilshare/show-and-tell), where I pick five favorites each month.
[CONTRIBUTING.md](CONTRIBUTING.md) gives the steps.

## Licence

Apache License 2.0, in [LICENSE](LICENSE).
