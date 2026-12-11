//! The Madgwick filter of `ahrs`: gyroscope, accelerometer and magnetometer samples of a level
//! turn at 30°/s go in, and the heading of the board comes out.

#![no_main]
#![no_std]

mod allocator;

use ahrs::{Ahrs, Madgwick};
use core::hint::black_box;
use hilshare_run::Budget;
use libtock::console::Console;
use libtock::runtime::set_main;
use nalgebra::Vector3;

set_main! {main}
// Keep this equal to `--stack` in build-tab.sh.
hilshare_run::stack_size! {0x4000}

const SAMPLE_PERIOD_SECONDS: f32 = 0.01;
const FILTER_GAIN: f32 = 0.1;
const UPDATE_COUNT: usize = 400;
/// 30°/s about the up axis.
const TURN_RATE_RADIANS_PER_SECOND: f32 = core::f32::consts::FRAC_PI_6;
/// `2 cos(0.3°)`: the heading turns 0.3° in each sample.
const TWO_COSINE_OF_STEP: f32 = 1.999_972_6;
/// The field of the Earth in north-west-up axes: 0.5 north, 0.866 down, a dip of 60°.
const FIELD_NORTH: f32 = 0.5;
const FIELD_UP: f32 = -0.866_025_4;
/// `0.5 cos(0.3°)` and `−0.5 sin(0.3°)`: the field in the axes of the board after one sample.
const FIRST_FIELD_X: f32 = 0.499_993_15;
const FIRST_FIELD_Y: f32 = -0.002_617_982;
const ONE_UPDATE_HEADING: f32 = 0.3;
const ONE_UPDATE_TOLERANCE: f32 = 0.1;
const ONE_UPDATE_BUDGET: Budget = Budget {
    nucleo_f411re: 15,
    raspberry_pi_pico_2: 19,
    xiao_esp32c3: 151,
    nrf52840_dk: 27,
    nucleo_h753zi: 4,
};
const TURN_HEADING: f32 = 120.0;
const TURN_TOLERANCE: f32 = 1.0;
const TURN_120_DEGREES_BUDGET: Budget = Budget {
    nucleo_f411re: 3164,
    raspberry_pi_pico_2: 2215,
    xiao_esp32c3: 54892,
    nrf52840_dk: 5546,
    nucleo_h753zi: 755,
};

/// The magnetometer x and y after each sample: `(0.5 cos ψ, −0.5 sin ψ)` with `ψ = 0.3°·(k+1)`,
/// by `v[k] = 2 cos(0.3°) v[k−1] − v[k−2]`. z stays `FIELD_UP`.
fn magnetometer_samples() -> [[f32; 2]; UPDATE_COUNT] {
    let mut samples = [[0.0f32; 2]; UPDATE_COUNT];
    let (mut x_previous, mut x_current) = (FIELD_NORTH, FIRST_FIELD_X);
    let (mut y_previous, mut y_current) = (0.0f32, FIRST_FIELD_Y);
    for sample in samples.iter_mut() {
        *sample = [x_current, y_current];
        let x_next = TWO_COSINE_OF_STEP * x_current - x_previous;
        let y_next = TWO_COSINE_OF_STEP * y_current - y_previous;
        (x_previous, x_current) = (x_current, x_next);
        (y_previous, y_current) = (y_current, y_next);
    }
    samples
}

/// Runs the filter on each sample, then gives the heading in degrees, or NaN on an error.
fn heading_after(filter: &mut Madgwick<f32>, samples: &[[f32; 2]]) -> f32 {
    let gyroscope = Vector3::new(0.0, 0.0, TURN_RATE_RADIANS_PER_SECOND);
    let accelerometer = Vector3::new(0.0, 0.0, 1.0);
    for sample in samples {
        let magnetometer = Vector3::new(sample[0], sample[1], FIELD_UP);
        if filter
            .update(&gyroscope, &accelerometer, &magnetometer)
            .is_err()
        {
            return f32::NAN;
        }
    }
    filter.quat().euler_angles().2.to_degrees()
}

fn main() {
    let Some(mut run) = hilshare_run::start!(Console::writer()) else {
        return;
    };
    let samples = magnetometer_samples();
    run.check("one_update")
        .budget(ONE_UPDATE_BUDGET)
        .setup(|| Madgwick::new(SAMPLE_PERIOD_SECONDS, FILTER_GAIN))
        .expect_close(ONE_UPDATE_HEADING, ONE_UPDATE_TOLERANCE, |filter| {
            heading_after(filter, black_box(&samples[..1]))
        });
    run.check("turn_120_degrees")
        .budget(TURN_120_DEGREES_BUDGET)
        .setup(|| Madgwick::new(SAMPLE_PERIOD_SECONDS, FILTER_GAIN))
        .expect_close(TURN_HEADING, TURN_TOLERANCE, |filter| {
            heading_after(filter, black_box(&samples))
        });
    run.finish();
}
