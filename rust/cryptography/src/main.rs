//! SHA-256 and AES-128 of the RustCrypto crates `sha2` and `aes`, against FIPS test vectors and
//! a 4096-byte buffer.

#![no_main]
#![no_std]

mod allocator;

use core::hint::black_box;

use aes::cipher::{BlockCipherEncrypt, KeyInit};
use aes::Aes128;
use hilshare_run::{Budget, HexadecimalBytes};
use libtock::console::Console;
use libtock::runtime::set_main;
use sha2::{Digest, Sha256};

set_main! {main}
// Keep this equal to `--stack` in build-tab.sh.
hilshare_run::stack_size! {0x4000}

const BUFFER_LENGTH: usize = 4096;
const BLOCK_COUNT: usize = BUFFER_LENGTH / 16;
const KEY: [u8; 16] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
];
const FIPS197_PLAINTEXT: [u8; 16] = [
    0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
];
const FIPS197_CIPHERTEXT: [u8; 16] = [
    0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4, 0xc5, 0x5a,
];
const SHA256_ABC: [u8; 32] = [
    0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22, 0x23,
    0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00, 0x15, 0xad,
];
const SHA256_BUFFER: [u8; 32] = [
    0xd4, 0x1d, 0x43, 0x8c, 0x37, 0x91, 0x10, 0xc7, 0xf7, 0xb2, 0xc5, 0x61, 0xb1, 0xf0, 0x4f, 0x26,
    0xc1, 0xb4, 0x54, 0x91, 0x10, 0x79, 0x1f, 0x8e, 0x02, 0x2f, 0x48, 0x97, 0x42, 0x80, 0xc1, 0x3e,
];
const AES128_BUFFER_LAST_BLOCK: [u8; 16] = [
    0x08, 0x1a, 0x4a, 0xfd, 0x56, 0x27, 0xe2, 0x0c, 0xf0, 0x6b, 0x36, 0x81, 0x2c, 0x68, 0x29, 0xe9,
];
const SHA256_ABC_BUDGET: Budget = Budget {
    nucleo_f411re: 36,
    raspberry_pi_pico_2: 78,
    xiao_esp32c3: 432,
    nrf52840_dk: 69,
    nucleo_h753zi: 7,
};
const SHA256_4096_BYTES_BUDGET: Budget = Budget {
    nucleo_f411re: 2105,
    raspberry_pi_pico_2: 1352,
    xiao_esp32c3: 2504,
    nrf52840_dk: 4095,
    nucleo_h753zi: 278,
};
const AES128_FIPS197_BUDGET: Budget = Budget {
    nucleo_f411re: 52,
    raspberry_pi_pico_2: 30,
    xiao_esp32c3: 38,
    nrf52840_dk: 85,
    nucleo_h753zi: 7,
};
const AES128_4096_BYTES_BUDGET: Budget = Budget {
    nucleo_f411re: 13084,
    raspberry_pi_pico_2: 7141,
    xiao_esp32c3: 7217,
    nrf52840_dk: 20736,
    nucleo_h753zi: 1554,
};

fn main() {
    let Some(mut run) = hilshare_run::start!(Console::writer()) else {
        return;
    };
    // buffer[index] = (index × 31 + 7) mod 256, in AES blocks.
    let mut buffer = [[0u8; 16]; BLOCK_COUNT];
    for (index, byte) in buffer.as_flattened_mut().iter_mut().enumerate() {
        *byte = (index * 31 + 7) as u8;
    }
    let cipher = Aes128::new((&KEY).into());

    run.check("sha256_abc")
        .budget(SHA256_ABC_BUDGET)
        .expect(HexadecimalBytes(SHA256_ABC), || {
            let digest: [u8; 32] = Sha256::digest(black_box(b"abc")).into();
            HexadecimalBytes(digest)
        });
    run.check("sha256_4096_bytes")
        .budget(SHA256_4096_BYTES_BUDGET)
        .expect(HexadecimalBytes(SHA256_BUFFER), || {
            let digest: [u8; 32] = Sha256::digest(black_box(buffer.as_flattened())).into();
            HexadecimalBytes(digest)
        });
    run.check("aes128_fips197")
        .budget(AES128_FIPS197_BUDGET)
        .expect(HexadecimalBytes(FIPS197_CIPHERTEXT), || {
            let mut block = black_box(FIPS197_PLAINTEXT);
            cipher.encrypt_block((&mut block).into());
            HexadecimalBytes(block)
        });
    run.check("aes128_4096_bytes")
        .budget(AES128_4096_BYTES_BUDGET)
        .setup(|| buffer)
        .expect(HexadecimalBytes(AES128_BUFFER_LAST_BLOCK), |buffer| {
            let buffer = black_box(buffer);
            for block in buffer.iter_mut() {
                cipher.encrypt_block(block.into());
            }
            HexadecimalBytes(buffer[BLOCK_COUNT - 1])
        });
    run.finish();
}
