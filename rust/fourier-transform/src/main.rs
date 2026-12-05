//! A 256-point real FFT of `microfft`, of a signal with two tones. The two largest bins must be
//! the two tones.

#![no_main]
#![no_std]

mod allocator;

use core::fmt::{Display, Formatter};
use core::hint::black_box;

use hilshare_run::Budget;
use libtock::console::Console;
use libtock::runtime::set_main;

set_main! {main}
// Keep this equal to `--stack` in build-tab.sh.
hilshare_run::stack_size! {0x4000}

const SAMPLE_COUNT: usize = 256;
/// `sin(2π·10/256)`, `2 cos(2π·10/256)`: amplitude 1 at bin 10.
const LOW_TONE_FIRST_SAMPLE: f32 = 0.24298018;
const LOW_TONE_TWO_COSINE: f32 = 1.9400625;
/// `0.5 sin(2π·37/256)`, `2 cos(2π·37/256)`: amplitude 0.5 at bin 37.
const HIGH_TONE_FIRST_SAMPLE: f32 = 0.3941732;
const HIGH_TONE_TWO_COSINE: f32 = 1.2304631;
const LOW_TONE_BIN: usize = 10;
const HIGH_TONE_BIN: usize = 37;
/// `|X[k]|² = (A·N/2)²` for a sine of amplitude `A` at bin `k`.
const LOW_TONE_POWER: f32 = 16384.0;
const HIGH_TONE_POWER: f32 = 4096.0;
const POWER_TOLERANCE: f32 = 0.02;
const REAL_TRANSFORM_256_BUDGET: Budget = Budget {
    nucleo_f411re: 5663,
    raspberry_pi_pico_2: 3929,
    xiao_esp32c3: 3208,
    nrf52840_dk: 9352,
    nucleo_h753zi: 1034,
};

/// The largest bin, the second largest bin, and whether the power of each tone is within
/// `POWER_TOLERANCE` of its expected value.
#[derive(PartialEq)]
struct Peaks {
    first: usize,
    second: usize,
    powers_in_tolerance: bool,
}

impl Display for Peaks {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{},{}", self.first, self.second)?;
        if !self.powers_in_tolerance {
            write!(formatter, ",power_outside_tolerance")?;
        }
        Ok(())
    }
}

const EXPECTED_PEAKS: Peaks = Peaks {
    first: LOW_TONE_BIN,
    second: HIGH_TONE_BIN,
    powers_in_tolerance: true,
};

fn main() {
    let Some(mut run) = hilshare_run::start!(Console::writer()) else {
        return;
    };
    run.check("real_transform_256")
        .budget(REAL_TRANSFORM_256_BUDGET)
        .setup(signal)
        .expect(EXPECTED_PEAKS, |samples| {
            let bins = microfft::real::rfft_256(black_box(samples));
            let mut powers = [0.0f32; SAMPLE_COUNT / 2];
            for (power, bin) in powers.iter_mut().zip(bins.iter()) {
                *power = bin.norm_sqr();
            }
            let (first, second) = largest_bins(&powers);
            Peaks {
                first,
                second,
                powers_in_tolerance: within_tolerance(powers[LOW_TONE_BIN], LOW_TONE_POWER)
                    && within_tolerance(powers[HIGH_TONE_BIN], HIGH_TONE_POWER),
            }
        });
    run.finish();
}

/// Two tones by `tone[n] = two_cosine · tone[n−1] − tone[n−2]`, with `tone[0] = 0`.
fn signal() -> [f32; SAMPLE_COUNT] {
    let mut samples = [0.0f32; SAMPLE_COUNT];
    let (mut low_previous, mut low_current) = (0.0f32, LOW_TONE_FIRST_SAMPLE);
    let (mut high_previous, mut high_current) = (0.0f32, HIGH_TONE_FIRST_SAMPLE);
    for sample in samples.iter_mut().skip(1) {
        *sample = low_current + high_current;
        let low_next = LOW_TONE_TWO_COSINE * low_current - low_previous;
        let high_next = HIGH_TONE_TWO_COSINE * high_current - high_previous;
        (low_previous, low_current) = (low_current, low_next);
        (high_previous, high_current) = (high_current, high_next);
    }
    samples
}

/// The two bins of largest power in 1..=127. Bin 0 holds DC in `re` and Nyquist in `im`.
fn largest_bins(powers: &[f32; SAMPLE_COUNT / 2]) -> (usize, usize) {
    let (mut first, mut second) = (1, 2);
    if powers[second] > powers[first] {
        (first, second) = (second, first);
    }
    for (bin, &power) in powers.iter().enumerate().skip(3) {
        if power > powers[first] {
            (first, second) = (bin, first);
        } else if power > powers[second] {
            second = bin;
        }
    }
    (first, second)
}

fn within_tolerance(power: f32, expected: f32) -> bool {
    power >= expected * (1.0 - POWER_TOLERANCE) && power <= expected * (1.0 + POWER_TOLERANCE)
}
