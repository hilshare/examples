# fourier-transform-cpp

This app runs a 256-point real FFT of KISS FFT 131.2.0 on a signal with two tones. The two largest bins must be the two tones. The same source of KISS FFT runs on each of the five boards. The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-cpp](https://github.com/hilshare/template-cpp)
with three changes:

1. The package name `fourier-transform-cpp`, in `Makefile`.
2. KISS FFT: one `fetch` line in `fetch-dependencies.sh`, and its sources and include path in `Makefile`:

   ```make
   C_SRCS := third-party/kissfft/kiss_fft.c third-party/kissfft/kiss_fftr.c
   override CPPFLAGS += -Ithird-party/kissfft
   ```

3. The checks in `main.cc`.

Everything else comes from the template. Each check in `main.cc` has a budget for each board:
1.1 × the mean time of one run, rounded up.

## Run it

From this folder, `./build-tab.sh` builds `build/fourier-transform-cpp.tab`
([what you need](../../README.md#build-on-your-own-machine)). In a workflow, build in one job, then
run the action on the TAB in a second job with these permissions, as
[board.yml](../../.github/workflows/board.yml) does:

```yaml
permissions:
  contents: read
  id-token: write

steps:
  - uses: hilshare/action@v1
    with:
      app: build/fourier-transform-cpp.tab
      board: all
```

To run on one board, name it, for example `board: nucleo-f411re`.
