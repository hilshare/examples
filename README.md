# HILShare examples

Six Tock apps, made from the HILShare templates, that run on five physical boards from each push:
an ST Nucleo-F411RE, a Raspberry Pi Pico 2, a Seeed Studio XIAO ESP32-C3, a Nordic nRF52840-DK and
an ST Nucleo-H753ZI. Each app builds one source of its library for each board: Cortex-M4,
Cortex-M33, Cortex-M7 and RV32IMC. You need no board, no token and no secret.

One push runs six TABs on five boards, so it uses 30 of the 60 runs that an account has each day.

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

## Made your own?

Open a pull request, or post it in
[Show and tell](https://github.com/orgs/hilshare/discussions/categories/show-and-tell).

## Contribute

[CONTRIBUTING.md](CONTRIBUTING.md) gives the steps.

## Licence

Apache License 2.0. Refer to [LICENSE](LICENSE). HILShare is a trademark of Anmol Kathail. The
licence gives no right to the name.
