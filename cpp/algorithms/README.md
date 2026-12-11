# algorithms-cpp

This app runs three classic algorithms with no library: the primes below 100,000 with a bit sieve,
the shortest path across a 64×64 grid map with A*, and a 9-sample median filter over 1,024 noisy
12-bit sensor samples. Walls every 8 rows make A* wind across the whole map, so the path is 548
steps. The Rust example runs the same code, so the two figures compare the compilers (LLVM and GCC
13), not two libraries. Both use the template flags as they are: Rust gets `-O3` with LTO and fixed
addresses, C++ gets `-O3`, `-fno-math-errno` and position-independent code on the Arm boards. The times are in
[the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-cpp](https://github.com/hilshare/template-cpp)
with two changes:

1. The package name `algorithms-cpp`, in `Makefile`.
2. The checks in `main.cc`.

Everything else comes from the template. Each check has a budget for each board: 1.1 × the highest
of three runs, rounded up.

## Run it

From this folder, run `./fetch-dependencies.sh` once, then `./build-tab.sh` builds
`build/algorithms-cpp.tab` ([what you need](../../README.md#build-on-your-own-machine)). In a
workflow, build in one job and upload the TAB. In a second job, download it to `tabs/` and run the
action with these permissions, as [board.yml](../../.github/workflows/board.yml) does:

```yaml
permissions:
  contents: read
  id-token: write

steps:
  - uses: hilshare/action@v1
    with:
      app: tabs/algorithms-cpp.tab
      board: all
```

To run on one board, name it, for example `board: nucleo-f411re`.
