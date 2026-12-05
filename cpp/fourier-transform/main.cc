// A 256-point real FFT of KISS FFT, of a signal with two tones. The two largest bins must be the
// two tones.

#include <kiss_fftr.h>

#include "hilshare/run.h"

namespace {

constexpr int sample_count = 256;
// sin(2π·10/256), 2 cos(2π·10/256): amplitude 1 at bin 10.
constexpr float low_tone_first_sample = 0.24298018f;
constexpr float low_tone_two_cosine = 1.9400625f;
// 0.5 sin(2π·37/256), 2 cos(2π·37/256): amplitude 0.5 at bin 37.
constexpr float high_tone_first_sample = 0.3941732f;
constexpr float high_tone_two_cosine = 1.2304631f;
constexpr int low_tone_bin = 10;
constexpr int high_tone_bin = 37;
// |X[k]|² = (A·N/2)² for a sine of amplitude A at bin k.
constexpr float low_tone_power = 16384.0f;
constexpr float high_tone_power = 4096.0f;
constexpr float power_tolerance = 0.02f;
constexpr Budget kiss_fftr_alloc_budget{
    .nucleo_f411re = 10232, .raspberry_pi_pico_2 = 6520, .xiao_esp32c3 = 12631, .nrf52840_dk = 16785, .nucleo_h753zi = 1881};
constexpr Budget real_transform_256_budget{
    .nucleo_f411re = 3377, .raspberry_pi_pico_2 = 2368, .xiao_esp32c3 = 3973, .nrf52840_dk = 5688, .nucleo_h753zi = 686};

// The largest bin, the second largest bin, and whether the power of each tone is within
// power_tolerance of its expected value.
struct Peaks {
  int first;
  int second;
  bool powers_in_tolerance;
};

bool operator==(const Peaks& left, const Peaks& right) {
  return left.first == right.first && left.second == right.second &&
         left.powers_in_tolerance == right.powers_in_tolerance;
}

// The answer text of a Peaks answer. report() of hilshare/run.h finds it by argument-dependent lookup.
void format_answer(char (&printed)[answer_size], Peaks answer) {
  snprintf(printed, sizeof(printed), "%d,%d%s", answer.first, answer.second,
           answer.powers_in_tolerance ? "" : ",power_outside_tolerance");
}

constexpr Peaks expected_peaks{low_tone_bin, high_tone_bin, true};

// The memory of kiss_fftr_alloc: the state, the twiddles and the scratch buffer.
alignas(8) unsigned char transform_memory[4096];
kiss_fftr_cfg configuration = nullptr;
float samples[sample_count];

// Two tones by tone[n] = two_cosine · tone[n−1] − tone[n−2], with tone[0] = 0.
void signal(float* output) {
  float low_previous = 0.0f, low_current = low_tone_first_sample;
  float high_previous = 0.0f, high_current = high_tone_first_sample;
  output[0] = 0.0f;
  for (int index = 1; index < sample_count; index++) {
    output[index] = low_current + high_current;
    float low_next = low_tone_two_cosine * low_current - low_previous;
    float high_next = high_tone_two_cosine * high_current - high_previous;
    low_previous = low_current;
    low_current = low_next;
    high_previous = high_current;
    high_current = high_next;
  }
}

bool within_tolerance(float power, float expected) {
  return power >= expected * (1.0f - power_tolerance) && power <= expected * (1.0f + power_tolerance);
}

// The two bins of largest power in 1..127. Bin 0 holds DC.
Peaks largest_bins(const float* powers) {
  int first = 1, second = 2;
  if (powers[second] > powers[first]) {
    first = 2;
    second = 1;
  }
  for (int bin = 3; bin < sample_count / 2; bin++) {
    if (powers[bin] > powers[first]) {
      second = first;
      first = bin;
    } else if (powers[bin] > powers[second]) {
      second = bin;
    }
  }
  return Peaks{first, second, false};
}

}  // namespace

int main() {
  Run run{};
  if (!start_run(run)) {
    return 0;
  }
  // kiss_fftr_alloc computes the twiddles with cos and sin.
  check(run, "kiss_fftr_alloc", true, [] {
    size_t memory_length = sizeof(transform_memory);
    configuration = kiss_fftr_alloc(sample_count, 0, transform_memory, &memory_length);
    return configuration != nullptr;
  }, {.budget = kiss_fftr_alloc_budget});
  if (configuration != nullptr) {
    signal(samples);
    check(run, "real_transform_256", expected_peaks, [] {
      keep(samples);
      kiss_fft_cpx bins[sample_count / 2 + 1];
      kiss_fftr(configuration, samples, bins);
      float powers[sample_count / 2];
      for (int bin = 0; bin < sample_count / 2; bin++) {
        powers[bin] = bins[bin].r * bins[bin].r + bins[bin].i * bins[bin].i;
      }
      Peaks peaks = largest_bins(powers);
      peaks.powers_in_tolerance = within_tolerance(powers[low_tone_bin], low_tone_power) &&
                                  within_tolerance(powers[high_tone_bin], high_tone_power);
      return peaks;
    }, {.budget = real_transform_256_budget});
  }
  finish_run(run);
  return 0;
}
