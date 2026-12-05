# competitive-programming-rust

This app solves three problems with fixed inputs: the primes below 100 000, an edit distance, and the solutions of 8 queens. The same source of the solutions runs on each of the five boards.

## Changes from the template

This directory is `board/` of [hilshare/template-rust](https://github.com/hilshare/template-rust)
with two changes:

1. The package name `competitive-programming-rust`, in `Cargo.toml` and as `PACKAGE_NAME` in `build-tab.sh`.
2. The checks in `src/main.rs`.

The other files are the files of the template. Each check in `src/main.rs` has a budget for each
board: `ceil(1.1 × us)` of one run on HILShare kernel `0.4.1`, and `0.4.2` on the Nucleo-H753ZI.

## Run

`./build-tab.sh` writes `target/tab/competitive-programming-rust.tab`. In your own repository, run this step
after the build, in a job with these permissions:

```yaml
permissions:
  contents: read
  id-token: write

steps:
  - uses: hilshare/action@v1
    with:
      app: target/tab/competitive-programming-rust.tab
      board: all
```

To run on one board, name it, for example `board: nucleo-f411re`.
