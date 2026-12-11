// The Kalman filter of TinyEKF, with a linear model: position readings of a robot at constant
// velocity, with ±0.5 m of noise, go in, and the position and velocity of the robot come out.

#include <math.h>
#include <stdint.h>

#define EKF_N 4
#define EKF_M 2
#include <tinyekf.h>

#include "hilshare/run.h"

namespace {

constexpr int step_count = 200;
constexpr float time_step_seconds = 0.1f;
// The true velocity in m/s. The robot starts at (0, 0).
constexpr float velocity_x = 1.0f;
constexpr float velocity_y = 0.5f;
// The spectral density of the white-noise acceleration of the motion model, in m²/s³.
constexpr float acceleration_noise = 0.01f;
// The variance of a reading with uniform noise in ±0.5 m: 1²/12.
constexpr float reading_variance = 1.0f / 12.0f;
constexpr uint32_t noise_seed = 0x6D2B79F5;
// The x estimate after the first reading.
constexpr float one_step_position_x = -0.1361035f;
constexpr float one_step_tolerance = 0.001f;
constexpr Budget one_step_budget{
    .nucleo_f411re = 108, .raspberry_pi_pico_2 = 110, .xiao_esp32c3 = 466, .nrf52840_dk = 177, .nucleo_h753zi = 14};
// The distance from the estimate to the true position (20, 10) after 200 steps.
constexpr float track_error = 0.0f;
constexpr float track_tolerance = 0.25f;
constexpr Budget track_200_steps_budget{
    .nucleo_f411re = 21724, .raspberry_pi_pico_2 = 13036, .xiao_esp32c3 = 88921, .nrf52840_dk = 35278, .nucleo_h753zi = 2518};

constexpr float t = time_step_seconds;
// x = F x: constant velocity.
constexpr float transition[EKF_N * EKF_N] = {
    1, 0, t, 0,
    0, 1, 0, t,
    0, 0, 1, 0,
    0, 0, 0, 1,
};
constexpr float position_noise = acceleration_noise * t * t * t / 3.0f;
constexpr float cross_noise = acceleration_noise * t * t / 2.0f;
constexpr float velocity_noise = acceleration_noise * t;
// Q of white-noise acceleration.
constexpr float transition_noise[EKF_N * EKF_N] = {
    position_noise, 0, cross_noise, 0,
    0, position_noise, 0, cross_noise,
    cross_noise, 0, velocity_noise, 0,
    0, cross_noise, 0, velocity_noise,
};
// z = H x: a reading of the position.
constexpr float observation[EKF_M * EKF_N] = {
    1, 0, 0, 0,
    0, 1, 0, 0,
};
constexpr float observation_noise[EKF_M * EKF_M] = {
    reading_variance, 0,
    0, reading_variance,
};

float readings[step_count][EKF_M];

uint32_t xorshift32(uint32_t& state) {
  state ^= state << 13;
  state ^= state >> 17;
  state ^= state << 5;
  return state;
}

// The reading at t = 0.1 s·(k+1): the true position, plus noise of (xorshift32 >> 8) / 2²⁴ − 0.5
// in x, then in y.
void make_readings() {
  uint32_t state = noise_seed;
  for (int step = 0; step < step_count; step++) {
    float time = static_cast<float>(step + 1) * time_step_seconds;
    float noise_x = static_cast<float>(xorshift32(state) >> 8) / 16777216.0f - 0.5f;
    float noise_y = static_cast<float>(xorshift32(state) >> 8) / 16777216.0f - 0.5f;
    readings[step][0] = velocity_x * time + noise_x;
    readings[step][1] = velocity_y * time + noise_y;
  }
}

// State (0, 0, 0, 0), with variance 1 in each.
ekf_t initial_estimate() {
  constexpr float initial_variance[EKF_N] = {1, 1, 1, 1};
  ekf_t filter;
  ekf_initialize(&filter, initial_variance);
  return filter;
}

// One predict and update step. False if the innovation covariance doesn't invert.
bool step(ekf_t& filter, const float reading[EKF_M]) {
  const float predicted[EKF_N] = {filter.x[0] + t * filter.x[2], filter.x[1] + t * filter.x[3], filter.x[2],
                                  filter.x[3]};
  ekf_predict(&filter, predicted, transition, transition_noise);
  const float expected_reading[EKF_M] = {filter.x[0], filter.x[1]};
  return ekf_update(&filter, reading, expected_reading, observation, observation_noise);
}

}  // namespace

int main() {
  Run run{};
  if (!start_run(run)) {
    return 0;
  }
  make_readings();
  check_close_with_setup(run, "one_step", one_step_position_x, one_step_tolerance, initial_estimate,
                         [](ekf_t& filter) {
                           keep(readings);
                           return step(filter, readings[0]) ? filter.x[0] : NAN;
                         }, {.budget = one_step_budget});
  check_close_with_setup(run, "track_200_steps", track_error, track_tolerance, initial_estimate,
                         [](ekf_t& filter) {
                           keep(readings);
                           for (int index = 0; index < step_count; index++) {
                             if (!step(filter, readings[index])) {
                               return NAN;
                             }
                           }
                           float error_x = filter.x[0] - velocity_x * step_count * time_step_seconds;
                           float error_y = filter.x[1] - velocity_y * step_count * time_step_seconds;
                           return sqrtf(error_x * error_x + error_y * error_y);
                         }, {.budget = track_200_steps_budget});
  finish_run(run);
  return 0;
}
