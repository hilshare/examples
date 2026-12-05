# fourier-transform-cpp

This app runs a 256-point real FFT of KISS FFT 131.2.0 on a signal with two tones. The two largest bins must be the two tones. The same source of KISS FFT runs on each of the five boards.

## Changes from the template

This directory is `board/` of [hilshare/template-cpp](https://github.com/hilshare/template-cpp)
with three changes:

1. The package name `fourier-transform-cpp`, in `Makefile`.
2. KISS FFT: one `fetch` line in `fetch-dependencies.sh`, and its sources and include path in `Makefile`:

   ```make
   C_SRCS := third-party/kissfft/kiss_fft.c third-party/kissfft/kiss_fftr.c
   override CPPFLAGS += -Ithird-party/kissfft
   ```

3. The checks in `main.cc`.

The other files are the files of the template. Each check in `main.cc` has a budget for each
board: `ceil(1.1 × us)` of one run on HILShare kernel `0.4.1`, and `0.4.2` on the Nucleo-H753ZI.

## Run

`./build-tab.sh` writes `build/fourier-transform-cpp.tab`. In your own repository, run this step
after the build, in a job with these permissions:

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
