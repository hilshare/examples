# cryptography-cpp

This app runs SHA-256 and AES-128 of Mbed TLS 3.6.7, with a configuration that enables only these two, against FIPS test vectors and a 4096-byte buffer. The same source of Mbed TLS runs on each of the five boards. The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-cpp](https://github.com/hilshare/template-cpp)
with three changes:

1. The package name `cryptography-cpp`, in `Makefile`.
2. Mbed TLS: one `fetch` line in `fetch-dependencies.sh`, its sources and include path in `Makefile`, and `cryptography_mbedtls_config.h`:

   ```make
   C_SRCS := third-party/mbedtls/library/sha256.c third-party/mbedtls/library/aes.c \
       third-party/mbedtls/library/platform_util.c
   override CPPFLAGS += -I. -Ithird-party/mbedtls/include \
       -DMBEDTLS_CONFIG_FILE='"cryptography_mbedtls_config.h"'
   ```

3. The checks in `main.cc`.

Everything else comes from the template. Each check in `main.cc` has a budget for each board:
1.1 × the mean time of one run, rounded up.

## Run it

From this folder, `./build-tab.sh` builds `build/cryptography-cpp.tab`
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
      app: build/cryptography-cpp.tab
      board: all
```

To run on one board, name it, for example `board: nucleo-f411re`.
