# HILShare examples

[![Tested on HILShare](https://img.shields.io/badge/tested_on-HILShare-2457c5)](https://hilshare.dev)
[![Board](https://github.com/hilshare/examples/actions/workflows/board.yml/badge.svg)](https://github.com/hilshare/examples/actions/workflows/board.yml)

Six small apps with real libraries, three in Rust and three in C++. Every push runs all six on the
five dev boards on my desk: a Nucleo-F411RE, a Raspberry Pi Pico 2, a XIAO ESP32-C3, an
nRF52840-DK and a Nucleo-H753ZI. The same library source runs on four different cores: Arm
Cortex-M4, Cortex-M33 and Cortex-M7, and the RISC-V core of the XIAO.

| Example | Rust | C++ |
|---|---|---|
| SHA-256 and AES-128 | [rust/cryptography](rust/cryptography), with RustCrypto `sha2` and `aes` | [cpp/cryptography](cpp/cryptography), with Mbed TLS |
| A 256-point real FFT | [rust/fourier-transform](rust/fourier-transform), with `microfft` | [cpp/fourier-transform](cpp/fourier-transform), with KISS FFT |
| Three classic puzzles: primes, edit distance, 8 queens | [rust/competitive-programming](rust/competitive-programming) | [cpp/competitive-programming](cpp/competitive-programming) |

## The figures

The time of each check on each board, in microseconds, from
[one run](https://github.com/hilshare/examples/actions/runs/47475259769):

| Example | Check | Nucleo-F411RE | Raspberry Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI |
|---|---|---:|---:|---:|---:|---:|
| `competitive-programming-rust` | `primes_below_100000` | 10,978 | 5,597 | 6,513 | 35,287 | 1,287 |
| `competitive-programming-rust` | `edit_distance` | 2,840 | 1,694 | 2,146 | 8,617 | 657 |
| `competitive-programming-rust` | `eight_queens` | 1,055 | 641 | 648 | 2,846 | 149 |
| `competitive-programming-cpp` | `primes_below_100000` | 9,469 | 5,310 | 6,371 | 30,353 | 1,221 |
| `competitive-programming-cpp` | `edit_distance` | 2,274 | 1,322 | 2,162 | 8,106 | 546 |
| `competitive-programming-cpp` | `eight_queens` | 995 | 613 | 595 | 2,585 | 138 |
| `cryptography-rust` | `sha256_abc` | 33.2 | 406 | 608 | 92.7 | 13.7 |
| `cryptography-rust` | `sha256_4096_bytes` | 1,926 | 1,527 | 2,473 | 5,710 | 331 |
| `cryptography-rust` | `aes128_fips197` | 47.5 | 144 | 246 | 116 | 8.3 |
| `cryptography-rust` | `aes128_4096_bytes` | 11,872 | 6,586 | 6,769 | 30,003 | 1,421 |
| `cryptography-cpp` | `sha256_abc` | 94.5 | 200 | 239 | 336 | 14.6 |
| `cryptography-cpp` | `sha256_4096_bytes` | 3,792 | 2,391 | 2,884 | 12,979 | 496 |
| `cryptography-cpp` | `aes128_fips197` | 19.6 | 208 | 203 | 44.7 | 6.9 |
| `cryptography-cpp` | `aes128_4096_bytes` | 4,741 | 2,351 | 2,437 | 11,723 | 1,540 |
| `fourier-transform-rust` | `real_transform_256` | 5,190 | 4,134 | 3,132 | 16,564 | 945 |
| `fourier-transform-cpp` | `kiss_fftr_alloc` | 9,301 | 6,176 | 11,774 | 31,848 | 1,834 |
| `fourier-transform-cpp` | `real_transform_256` | 3,070 | 2,272 | 3,754 | 11,548 | 631 |

Before you compare these with a datasheet:

- Every board runs these with software floating point, which is why the FFTs are slow.
- The nRF52840-DK keeps its flash cache off for now, and the Nucleo-H753ZI its data cache.
- The Pico 2 and the XIAO run code from external flash through a cache, so a short check like
  `sha256_abc` mostly measures the cold cache.
- These are real boards, so the next run gives figures that are a little different.

## Try it with your own library

1. Start from [hilshare/template-rust](https://github.com/hilshare/template-rust) or
   [hilshare/template-cpp](https://github.com/hilshare/template-cpp).
2. Add your library to `board/Cargo.toml`, or its sources to `board/Makefile`.
3. Write your checks in `board/src/main.rs` or `board/main.cc`.
4. Push. The workflow builds your app once for each board, and
   [hilshare/action](https://github.com/hilshare/action) runs it on the boards.

Each example here is exactly that, with a real library. Its README lists what it changed from the
template.

## All boards or one board

```yaml
- uses: hilshare/action@v1
  with:
    app: tabs/cryptography-rust.tab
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
␞HILSHARE_KERNEL_BOOT version=0.4.1 clock_hz=100000000
␞HILSHARE_KERNEL_APP_START name=cryptography-rust
HILSHARE_START_EXECUTION
HILSHARE_FIRMWARE=0.1.0
running sha256_abc
HILSHARE_CHECK name=sha256_abc status=PASS answer=ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad cycles=3323 us=33.23 overhead_us=15.46 budget_us=37 stack_bytes=5416
running sha256_4096_bytes
HILSHARE_CHECK name=sha256_4096_bytes status=PASS answer=d41d438c379110c7f7b2c561b1f04f26c1b4549110791f8e022f48974280c13e cycles=192555 us=1925.55 overhead_us=15.46 budget_us=2119 stack_bytes=5416
running aes128_fips197
HILSHARE_CHECK name=aes128_fips197 status=PASS answer=69c4e0d86a7b0430d8cdb78070b4c55a cycles=4746 us=47.46 overhead_us=15.46 budget_us=53 stack_bytes=5416
running aes128_4096_bytes
HILSHARE_CHECK name=aes128_4096_bytes status=PASS answer=081a4afd5627e20cf06b36812c6829e9 cycles=1186690 us=11866.90 overhead_us=15.46 budget_us=13054 stack_bytes=5416
HILSHARE_CHECKS_PASSED=4/4
HILSHARE_RESULT=PASS
␞HILSHARE_KERNEL_APP_EXIT name=cryptography-rust code=0 flash=32768 ram=32768 stack=5632 heap=0 grants=1196 syscalls=1247 timeslices=0
```

Each app is a [Tock](https://github.com/tock/tock) app. Tock keeps each app in its own memory, so a
crash only stops the app.

## Made your own?

Open a pull request, or post it in
[Show and tell](https://github.com/orgs/hilshare/discussions/categories/show-and-tell).
[CONTRIBUTING.md](CONTRIBUTING.md) gives the steps.

## Licence

Apache License 2.0, in [LICENSE](LICENSE).
