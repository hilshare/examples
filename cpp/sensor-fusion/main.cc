// The AHRS of x-io Fusion: gyroscope, accelerometer and magnetometer samples of a level turn at
// 30°/s go in, and the heading of the board comes out.

#include <Fusion.h>

#include "hilshare/run.h"

namespace {

constexpr int update_count = 400;
// 30°/s about the up axis. Fusion takes degrees per second.
constexpr float turn_rate_degrees_per_second = 30.0f;
// 2 cos(0.3°): the heading turns 0.3° in each sample at 100 Hz.
constexpr float two_cosine_of_step = 1.99997258f;
// The field of the Earth in north-west-up axes: 0.5 north, 0.866 down, a dip of 60°.
constexpr float field_north = 0.5f;
constexpr float field_up = -0.866025404f;
// 0.5 cos(0.3°) and −0.5 sin(0.3°): the field in the axes of the board after one sample.
constexpr float first_field_x = 0.499993146f;
constexpr float first_field_y = -0.00261798192f;
constexpr float one_update_heading = 0.3f;
constexpr float one_update_tolerance = 0.1f;
constexpr Budget one_update_budget{
    .nucleo_f411re = 23, .raspberry_pi_pico_2 = 20, .xiao_esp32c3 = 128, .nrf52840_dk = 39, .nucleo_h753zi = 5};
constexpr float turn_heading = 120.0f;
constexpr float turn_tolerance = 1.0f;
constexpr Budget turn_120_degrees_budget{
    .nucleo_f411re = 2163, .raspberry_pi_pico_2 = 1269, .xiao_esp32c3 = 36807, .nrf52840_dk = 3559, .nucleo_h753zi = 419};

// The magnetometer x and y after each sample: (0.5 cos ψ, −0.5 sin ψ) with ψ = 0.3°·(k+1), by
// v[k] = 2 cos(0.3°) v[k−1] − v[k−2]. z stays field_up.
float magnetometer[update_count][2];

void make_magnetometer_samples() {
  float x_previous = field_north, x_current = first_field_x;
  float y_previous = 0.0f, y_current = first_field_y;
  for (int index = 0; index < update_count; index++) {
    magnetometer[index][0] = x_current;
    magnetometer[index][1] = y_current;
    float x_next = two_cosine_of_step * x_current - x_previous;
    float y_next = two_cosine_of_step * y_current - y_previous;
    x_previous = x_current;
    x_current = x_next;
    y_previous = y_current;
    y_current = y_next;
  }
}

// A filter at rest, with the default settings: 100 Hz, north-west-up, gain 0.5.
FusionAhrs fresh_filter() {
  FusionAhrs ahrs;
  FusionAhrsInitialise(&ahrs);
  return ahrs;
}

// Runs the filter on the first `count` samples, then gives the heading in degrees.
float heading_after(FusionAhrs& ahrs, int count) {
  const FusionVector gyroscope = {.axis = {0.0f, 0.0f, turn_rate_degrees_per_second}};
  const FusionVector accelerometer = {.axis = {0.0f, 0.0f, 1.0f}};
  for (int index = 0; index < count; index++) {
    const FusionVector field = {.axis = {magnetometer[index][0], magnetometer[index][1], field_up}};
    FusionAhrsUpdate(&ahrs, gyroscope, accelerometer, field);
  }
  return FusionQuaternionToEuler(FusionAhrsGetQuaternion(&ahrs)).angle.yaw;
}

}  // namespace

int main() {
  Run run{};
  if (!start_run(run)) {
    return 0;
  }
  make_magnetometer_samples();
  check_close_with_setup(run, "one_update", one_update_heading, one_update_tolerance, fresh_filter,
                         [](FusionAhrs& ahrs) {
                           keep(magnetometer);
                           return heading_after(ahrs, 1);
                         }, {.budget = one_update_budget});
  check_close_with_setup(run, "turn_120_degrees", turn_heading, turn_tolerance, fresh_filter,
                         [](FusionAhrs& ahrs) {
                           keep(magnetometer);
                           return heading_after(ahrs, update_count);
                         }, {.budget = turn_120_degrees_budget});
  finish_run(run);
  return 0;
}
