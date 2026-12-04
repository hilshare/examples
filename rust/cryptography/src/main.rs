//! SHA-256 and AES-128 of the RustCrypto crates `sha2` and `aes`, against FIPS test vectors and
//! a 4096-byte buffer.

#![no_main]
#![no_std]

mod allocator;
mod run;

use core::fmt::{Display, Formatter};
use core::hint::black_box;

use aes::cipher::{BlockCipherEncrypt, KeyInit};
use aes::Aes128;
use libtock::console::Console;
use libtock::runtime::set_main;
use run::{Budget, Run};
use sha2::{Digest, Sha256};

set_main! {main}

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
    nucleo_f411re: 1_000_000,
    raspberry_pi_pico_2: 1_000_000,
    xiao_esp32c3: 1_000_000,
    nrf52840_dk: 1_000_000,
    nucleo_h753zi: 1_000_000,
};
const SHA256_4096_BYTES_BUDGET: Budget = Budget {
    nucleo_f411re: 1_000_000,
    raspberry_pi_pico_2: 1_000_000,
    xiao_esp32c3: 1_000_000,
    nrf52840_dk: 1_000_000,
    nucleo_h753zi: 1_000_000,
};
const AES128_FIPS197_BUDGET: Budget = Budget {
    nucleo_f411re: 1_000_000,
    raspberry_pi_pico_2: 1_000_000,
    xiao_esp32c3: 1_000_000,
    nrf52840_dk: 1_000_000,
    nucleo_h753zi: 1_000_000,
};
const AES128_4096_BYTES_BUDGET: Budget = Budget {
    nucleo_f411re: 1_000_000,
    raspberry_pi_pico_2: 1_000_000,
    xiao_esp32c3: 1_000_000,
    nrf52840_dk: 1_000_000,
    nucleo_h753zi: 1_000_000,
};

/// Bytes as lowercase hexadecimal, with no separator.
#[derive(PartialEq)]
struct Bytes<const LENGTH: usize>([u8; LENGTH]);

impl<const LENGTH: usize> Display for Bytes<LENGTH> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        self.0
            .iter()
            .try_for_each(|byte| write!(formatter, "{byte:02x}"))
    }
}

fn main() {
    let Some(mut run) = Run::start(Console::writer()) else {
        return;
    };
    // buffer[index] = (index × 31 + 7) mod 256, in AES blocks.
    let mut buffer = [[0u8; 16]; BLOCK_COUNT];
    for (index, byte) in buffer.as_flattened_mut().iter_mut().enumerate() {
        *byte = (index * 31 + 7) as u8;
    }
    let cipher = Aes128::new((&KEY).into());

    run.check_within_budget("sha256_abc", Bytes(SHA256_ABC), SHA256_ABC_BUDGET, || {
        let digest: [u8; 32] = Sha256::digest(black_box(b"abc")).into();
        Bytes(digest)
    });
    run.check_within_budget(
        "sha256_4096_bytes",
        Bytes(SHA256_BUFFER),
        SHA256_4096_BYTES_BUDGET,
        || {
            let digest: [u8; 32] = Sha256::digest(black_box(buffer.as_flattened())).into();
            Bytes(digest)
        },
    );
    run.check_within_budget(
        "aes128_fips197",
        Bytes(FIPS197_CIPHERTEXT),
        AES128_FIPS197_BUDGET,
        || {
            let mut block = black_box(FIPS197_PLAINTEXT);
            cipher.encrypt_block((&mut block).into());
            Bytes(block)
        },
    );
    run.check_within_budget(
        "aes128_4096_bytes",
        Bytes(AES128_BUFFER_LAST_BLOCK),
        AES128_4096_BYTES_BUDGET,
        || {
            for block in black_box(&mut buffer).iter_mut() {
                cipher.encrypt_block(block.into());
            }
            Bytes(buffer[BLOCK_COUNT - 1])
        },
    );
    run.finish();
}
