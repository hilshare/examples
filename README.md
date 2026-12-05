# HILShare examples

Six small apps with real libraries, three in Rust and three in C++. Each push runs all six on the
five dev boards on my desk: an ST Nucleo-F411RE, a Raspberry Pi Pico 2, a Seeed Studio XIAO
ESP32-C3, a Nordic nRF52840-DK and an ST Nucleo-H753ZI. You need no board, no token and no secret.

Each one is an app for [Tock](https://github.com/tock/tock), an embedded operating system written in
Rust that keeps each app in its own memory. One library source builds for the four cores of the
boards: the Arm Cortex-M4, Cortex-M33 and Cortex-M7, and the RISC-V core of the XIAO, RV32IMC.

The build of each app is one file, a TAB. A TAB holds one TBF for each board, and a TBF is the app,
built for one board. One push runs six TABs on five boards, so it uses 30 of the 60 runs that an
account has each day.

| Example | Rust | C++ |
|---|---|---|
| Three problems with fixed inputs | [rust/competitive-programming](rust/competitive-programming) | [cpp/competitive-programming](cpp/competitive-programming) |
| SHA-256 and AES-128 | [rust/cryptography](rust/cryptography), with RustCrypto `sha2` and `aes` | [cpp/cryptography](cpp/cryptography), with Mbed TLS |
| A 256-point real FFT | [rust/fourier-transform](rust/fourier-transform), with `microfft` | [cpp/fourier-transform](cpp/fourier-transform), with KISS FFT |

## Your library on the boards

1. Start from [hilshare/template-rust](https://github.com/hilshare/template-rust) or
   [hilshare/template-cpp](https://github.com/hilshare/template-cpp).
2. Add your library to `board/Cargo.toml`, or its sources to `board/Makefile`.
3. Write your checks in `board/src/main.rs` or `board/main.cc`.
4. Push. The workflow builds one TAB with one TBF for each board, and
   [hilshare/action](https://github.com/hilshare/action) runs it on each board.

Each example here is this path with a real library. The README of each example names its
changes from the template.

## All boards or one board

```yaml
- uses: hilshare/action@v1
  with:
    app: tabs/cryptography-rust.tab
    board: all
```

`board: all` runs the TAB on each board that takes one of its TBFs. One board name, for example
`board: nucleo-f411re`, or a list runs on those boards only.
[.github/workflows/board.yml](.github/workflows/board.yml) runs the six TABs on each push.

The [README of the action](https://github.com/hilshare/action#limits) gives the limits of a run.

## Build

A Rust example needs elf2tab 0.13.0 (`cargo install elf2tab --version 0.13.0 --locked`). From its
directory, run `./build-tab.sh`. The TAB is `target/tab/<name>.tab`.

A C++ example needs `arm-none-eabi-gcc` and `riscv64-unknown-elf-gcc` of GCC 13, as on Ubuntu
24.04, `unzip` and elf2tab 0.13.0. From its directory, run `./fetch-dependencies.sh`, then
`./build-tab.sh`. The first build downloads newlib and libc++ for libtock-c, about 600 MB. The TAB
is `build/<name>.tab`.

Each TAB holds one TBF for each board.

## Output

A run of `cryptography-rust` on a Nucleo-F411RE with HILShare kernel `0.4.1`. `␞` is the byte
`0x1E`. The kernel prints the lines that start with `␞`, and the app prints the other lines.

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

## The figures

The time of each check on each board, in microseconds, from
[run 47475259769](https://github.com/hilshare/examples/actions/runs/47475259769) on HILShare kernel
`0.4.1`, and `0.4.2` on the Nucleo-H753ZI. These are real boards, so a second run gives figures
that are a little different.

| Example | Check | Nucleo-F411RE | Raspberry Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI |
|---|---|---:|---:|---:|---:|---:|
| `competitive-programming-rust` | `primes_below_100000` | 10977.95 | 5597.32 | 6513.01 | 35286.57 | 1286.63 |
| `competitive-programming-rust` | `edit_distance` | 2839.96 | 1694.02 | 2145.70 | 8617.28 | 656.82 |
| `competitive-programming-rust` | `eight_queens` | 1054.93 | 640.92 | 648.11 | 2846.26 | 148.70 |
| `competitive-programming-cpp` | `primes_below_100000` | 9469.20 | 5309.80 | 6370.61 | 30353.42 | 1221.18 |
| `competitive-programming-cpp` | `edit_distance` | 2273.66 | 1322.36 | 2161.87 | 8106.37 | 546.03 |
| `competitive-programming-cpp` | `eight_queens` | 995.22 | 613.36 | 595.31 | 2584.60 | 138.16 |
| `cryptography-rust` | `sha256_abc` | 33.16 | 405.68 | 608.35 | 92.70 | 13.74 |
| `cryptography-rust` | `sha256_4096_bytes` | 1925.57 | 1526.64 | 2472.58 | 5709.85 | 330.77 |
| `cryptography-rust` | `aes128_fips197` | 47.45 | 144.40 | 245.60 | 116.10 | 8.31 |
| `cryptography-rust` | `aes128_4096_bytes` | 11872.06 | 6586.00 | 6768.57 | 30003.45 | 1420.67 |
| `cryptography-cpp` | `sha256_abc` | 94.52 | 200.24 | 238.98 | 335.76 | 14.60 |
| `cryptography-cpp` | `sha256_4096_bytes` | 3791.78 | 2391.19 | 2883.53 | 12978.81 | 496.13 |
| `cryptography-cpp` | `aes128_fips197` | 19.56 | 208.42 | 202.65 | 44.70 | 6.94 |
| `cryptography-cpp` | `aes128_4096_bytes` | 4740.75 | 2351.27 | 2437.02 | 11722.76 | 1540.20 |
| `fourier-transform-rust` | `real_transform_256` | 5189.76 | 4134.02 | 3132.27 | 16563.68 | 945.36 |
| `fourier-transform-cpp` | `kiss_fftr_alloc` | 9301.49 | 6176.20 | 11774.10 | 31847.65 | 1834.19 |
| `fourier-transform-cpp` | `real_transform_256` | 3069.72 | 2271.74 | 3753.87 | 11547.65 | 631.39 |

## Made your own?

Open a pull request, or post it in
[Show and tell](https://github.com/orgs/hilshare/discussions/categories/show-and-tell).

## Contribute

[CONTRIBUTING.md](CONTRIBUTING.md) gives the steps.

## Licence

Apache License 2.0, in [LICENSE](LICENSE).
