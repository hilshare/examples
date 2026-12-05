# cryptography-cpp

This app runs SHA-256 and AES-128 of Mbed TLS 3.6.7, with a configuration that enables only these two, against FIPS test vectors and a 4096-byte buffer. The same source of Mbed TLS runs on each of the five boards.

## Changes from the template

This directory is `board/` of [hilshare/template-cpp](https://github.com/hilshare/template-cpp)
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

The other files are the files of the template. Each check in `main.cc` has a budget for each
board: `ceil(1.1 × us)` of one run on HILShare kernel `0.4.1`, and `0.4.2` on the Nucleo-H753ZI.

## Run

`./build-tab.sh` writes `build/cryptography-cpp.tab`. In your own repository, run this step
after the build, in a job with these permissions:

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
