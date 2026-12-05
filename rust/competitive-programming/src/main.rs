//! Three problems with fixed inputs: the primes below 100 000, an edit distance, and the
//! solutions of 8 queens.

#![no_main]
#![no_std]

mod allocator;

use core::hint::black_box;

use hilshare_run::Budget;
use libtock::console::Console;
use libtock::runtime::set_main;

set_main! {main}
// Keep this equal to `--stack` in build-tab.sh.
hilshare_run::stack_size! {0x4000}

const PRIMES_LIMIT: u32 = 100_000;
const PRIMES_EXPECTED: u32 = 9592;
/// Index `i` is the odd number `2i + 1`.
const ODD_COUNT: usize = (PRIMES_LIMIT / 2) as usize;
const SIEVE_WORDS: usize = ODD_COUNT.div_ceil(32);

const EDIT_SOURCE: &[u8] = b"the quick brown fox jumps over the lazy dog while five boxing wizards jump quickly past the sleeping cat";
const EDIT_TARGET: &[u8] = b"a quick brown dog jumps over the lazy fox as five boxing wizards jumped quickly by the sleepy black cat";
const EDIT_ROW_LENGTH: usize = EDIT_TARGET.len() + 1;
const EDIT_DISTANCE_EXPECTED: u32 = 25;

const QUEENS: u32 = 8;
const EIGHT_QUEENS_EXPECTED: u32 = 92;

const PRIMES_BELOW_100000_BUDGET: Budget = Budget {
    nucleo_f411re: 12076,
    raspberry_pi_pico_2: 6109,
    xiao_esp32c3: 6660,
    nrf52840_dk: 17975,
    nucleo_h753zi: 1415,
};
const EDIT_DISTANCE_BUDGET: Budget = Budget {
    nucleo_f411re: 3098,
    raspberry_pi_pico_2: 1801,
    xiao_esp32c3: 2310,
    nrf52840_dk: 4939,
    nucleo_h753zi: 515,
};
const EIGHT_QUEENS_BUDGET: Budget = Budget {
    nucleo_f411re: 1161,
    raspberry_pi_pico_2: 700,
    xiao_esp32c3: 713,
    nrf52840_dk: 1813,
    nucleo_h753zi: 164,
};

fn main() {
    let Some(mut run) = hilshare_run::start!(Console::writer()) else {
        return;
    };
    run.check("primes_below_100000")
        .budget(PRIMES_BELOW_100000_BUDGET)
        .expect(PRIMES_EXPECTED, || primes_below(black_box(PRIMES_LIMIT)));
    run.check("edit_distance")
        .budget(EDIT_DISTANCE_BUDGET)
        .expect(EDIT_DISTANCE_EXPECTED, || {
            edit_distance(black_box(EDIT_SOURCE), black_box(EDIT_TARGET))
        });
    run.check("eight_queens")
        .budget(EIGHT_QUEENS_BUDGET)
        .expect(EIGHT_QUEENS_EXPECTED, || {
            queen_placements(0, 0, 0, black_box((1 << QUEENS) - 1))
        });
    run.finish();
}

/// The primes below `limit`: a sieve of Eratosthenes over the odd numbers, one bit each.
/// Each task is `inline(never)`, so its arrays are in its own frame and not in that of `main`.
#[inline(never)]
fn primes_below(limit: u32) -> u32 {
    let mut composite = [0u32; SIEVE_WORDS];
    composite[0] |= 1;
    let mut odd = 3u32;
    while odd * odd < limit {
        let index = (odd / 2) as usize;
        if composite[index / 32] & (1 << (index % 32)) == 0 {
            let mut multiple = odd * odd;
            while multiple < limit {
                let multiple_index = (multiple / 2) as usize;
                composite[multiple_index / 32] |= 1 << (multiple_index % 32);
                multiple += 2 * odd;
            }
        }
        odd += 2;
    }
    let composite_count: u32 = composite.iter().map(|word| word.count_ones()).sum();
    1 + ODD_COUNT as u32 - composite_count
}

/// The Levenshtein distance, with one row: `row[j]` is the distance of the first `i`
/// source bytes to the first `j` target bytes.
#[inline(never)]
fn edit_distance(source: &[u8], target: &[u8]) -> u32 {
    let mut row = [0u16; EDIT_ROW_LENGTH];
    for (column, cell) in row.iter_mut().enumerate() {
        *cell = column as u16;
    }
    for (source_index, &source_byte) in source.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = source_index as u16 + 1;
        for (column, &target_byte) in target.iter().enumerate() {
            let above = row[column + 1];
            let substitution = diagonal + u16::from(source_byte != target_byte);
            row[column + 1] = substitution.min(above + 1).min(row[column] + 1);
            diagonal = above;
        }
    }
    u32::from(row[target.len()])
}

/// The placements of the remaining queens, one for each row. Each mask has one bit for each
/// column that a queen above attacks.
#[inline(never)]
fn queen_placements(columns: u32, diagonals: u32, anti_diagonals: u32, full: u32) -> u32 {
    if columns == full {
        return 1;
    }
    let mut free = full & !(columns | diagonals | anti_diagonals);
    let mut count = 0;
    while free != 0 {
        let column = free & free.wrapping_neg();
        free &= free - 1;
        count += queen_placements(
            columns | column,
            (diagonals | column) << 1,
            (anti_diagonals | column) >> 1,
            full,
        );
    }
    count
}
