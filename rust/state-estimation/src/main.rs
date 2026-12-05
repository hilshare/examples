//! The Kalman filter of `adskalman`: position readings of a robot at constant velocity, with
//! ±0.5 m of noise, go in, and the position and velocity of the robot come out.

#![no_main]
#![no_std]

mod allocator;

use adskalman::{
    KalmanFilterNoControl, ObservationModel, StateAndCovariance, TransitionModelLinearNoControl,
};
use core::hint::black_box;
use hilshare_run::Budget;
use libtock::console::Console;
use libtock::runtime::set_main;
use nalgebra::{Matrix2, Matrix2x4, Matrix4, Matrix4x2, Vector2, Vector4, U2, U4};

set_main! {main}
// Keep this equal to `--stack` in build-tab.sh.
hilshare_run::stack_size! {0x4000}

const STEP_COUNT: usize = 200;
const TIME_STEP_SECONDS: f32 = 0.1;
/// The true velocity in m/s. The robot starts at (0, 0).
const VELOCITY_X: f32 = 1.0;
const VELOCITY_Y: f32 = 0.5;
/// The spectral density of the white-noise acceleration of the motion model, in m²/s³.
const ACCELERATION_NOISE: f32 = 0.01;
/// The variance of a reading with uniform noise in ±0.5 m: `1²/12`.
const READING_VARIANCE: f32 = 1.0 / 12.0;
const NOISE_SEED: u32 = 0x6D2B_79F5;
/// The x estimate after the first reading, from a host run of this filter.
const ONE_STEP_POSITION_X: f32 = -0.136_103_5;
const ONE_STEP_TOLERANCE: f32 = 0.001;
const ONE_STEP_BUDGET: Budget = Budget {
    nucleo_f411re: 30,
    raspberry_pi_pico_2: 55,
    xiao_esp32c3: 341,
    nrf52840_dk: 53,
    nucleo_h753zi: 7,
};
/// The distance from the estimate to the true position (20, 10) after 200 steps.
const TRACK_ERROR: f32 = 0.0;
const TRACK_TOLERANCE: f32 = 0.25;
const TRACK_200_STEPS_BUDGET: Budget = Budget {
    nucleo_f411re: 6083,
    raspberry_pi_pico_2: 5527,
    xiao_esp32c3: 65437,
    nrf52840_dk: 10990,
    nucleo_h753zi: 1117,
};

/// `x = F x` with `F` of constant velocity, and `Q` of white-noise acceleration.
struct ConstantVelocityModel {
    transition: Matrix4<f32>,
    transition_transpose: Matrix4<f32>,
    transition_noise: Matrix4<f32>,
}

impl TransitionModelLinearNoControl<f32, U4> for ConstantVelocityModel {
    fn F(&self) -> &Matrix4<f32> {
        &self.transition
    }
    fn FT(&self) -> &Matrix4<f32> {
        &self.transition_transpose
    }
    fn Q(&self) -> &Matrix4<f32> {
        &self.transition_noise
    }
}

/// `z = H x`: a reading of the position.
struct PositionReadingModel {
    observation: Matrix2x4<f32>,
    observation_transpose: Matrix4x2<f32>,
    observation_noise: Matrix2<f32>,
}

impl ObservationModel<f32, U4, U2> for PositionReadingModel {
    fn H(&self) -> &Matrix2x4<f32> {
        &self.observation
    }
    fn HT(&self) -> &Matrix4x2<f32> {
        &self.observation_transpose
    }
    fn R(&self) -> &Matrix2<f32> {
        &self.observation_noise
    }
}

fn xorshift32(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

/// The reading at `t = 0.1 s·(k+1)`: the true position, plus noise of
/// `(xorshift32 >> 8) / 2²⁴ − 0.5` in x, then in y.
fn position_readings() -> [Vector2<f32>; STEP_COUNT] {
    let mut state = NOISE_SEED;
    let mut readings = [Vector2::zeros(); STEP_COUNT];
    for (step, reading) in readings.iter_mut().enumerate() {
        let time = (step + 1) as f32 * TIME_STEP_SECONDS;
        let noise_x = (xorshift32(&mut state) >> 8) as f32 / 16_777_216.0 - 0.5;
        let noise_y = (xorshift32(&mut state) >> 8) as f32 / 16_777_216.0 - 0.5;
        *reading = Vector2::new(VELOCITY_X * time + noise_x, VELOCITY_Y * time + noise_y);
    }
    readings
}

/// State (0, 0, 0, 0), with variance 1 in each.
fn initial_estimate() -> StateAndCovariance<f32, U4> {
    StateAndCovariance::new(Vector4::zeros(), Matrix4::identity())
}

fn main() {
    let Some(mut run) = hilshare_run::start!(Console::writer()) else {
        return;
    };
    let time = TIME_STEP_SECONDS;
    #[rustfmt::skip]
    let transition = Matrix4::new(
        1.0, 0.0, time, 0.0,
        0.0, 1.0, 0.0, time,
        0.0, 0.0, 1.0, 0.0,
        0.0, 0.0, 0.0, 1.0,
    );
    let position_noise = ACCELERATION_NOISE * time * time * time / 3.0;
    let cross_noise = ACCELERATION_NOISE * time * time / 2.0;
    let velocity_noise = ACCELERATION_NOISE * time;
    #[rustfmt::skip]
    let transition_noise = Matrix4::new(
        position_noise, 0.0, cross_noise, 0.0,
        0.0, position_noise, 0.0, cross_noise,
        cross_noise, 0.0, velocity_noise, 0.0,
        0.0, cross_noise, 0.0, velocity_noise,
    );
    let motion = ConstantVelocityModel {
        transition,
        transition_transpose: transition.transpose(),
        transition_noise,
    };
    let observation = Matrix2x4::new(1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    let reading_model = PositionReadingModel {
        observation,
        observation_transpose: observation.transpose(),
        observation_noise: Matrix2::identity() * READING_VARIANCE,
    };
    let filter = KalmanFilterNoControl::new(&motion, &reading_model);
    let readings = position_readings();
    let true_final_position = Vector2::new(
        VELOCITY_X * STEP_COUNT as f32 * TIME_STEP_SECONDS,
        VELOCITY_Y * STEP_COUNT as f32 * TIME_STEP_SECONDS,
    );

    run.check("one_step")
        .budget(ONE_STEP_BUDGET)
        .setup(initial_estimate)
        .expect_close(
            ONE_STEP_POSITION_X,
            ONE_STEP_TOLERANCE,
            |estimate| match filter.step(estimate, black_box(&readings[0])) {
                Ok(next) => next.state()[0],
                Err(_) => f32::NAN,
            },
        );
    run.check("track_200_steps")
        .budget(TRACK_200_STEPS_BUDGET)
        .setup(initial_estimate)
        .expect_close(TRACK_ERROR, TRACK_TOLERANCE, |estimate| {
            for reading in black_box(&readings) {
                match filter.step(estimate, reading) {
                    Ok(next) => *estimate = next,
                    Err(_) => return f32::NAN,
                }
            }
            (estimate.state().fixed_rows::<2>(0) - true_final_position).norm()
        });
    run.finish();
}
