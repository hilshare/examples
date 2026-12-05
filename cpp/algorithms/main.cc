// Plain code with no library: the primes below 100 000, an A* path across a 64×64 grid map, and
// a median filter of noisy sensor samples.

#include <stdint.h>
#include <string.h>

#include "hilshare/run.h"

namespace {

constexpr uint32_t primes_limit = 100000;
constexpr int primes_expected = 9592;
// Index i is the odd number 2i + 1.
constexpr uint32_t odd_count = primes_limit / 2;
constexpr uint32_t sieve_words = (odd_count + 31) / 32;
constexpr Budget primes_below_100000_budget{
    .nucleo_f411re = 10417, .raspberry_pi_pico_2 = 5824, .xiao_esp32c3 = 6984, .nrf52840_dk = 16490, .nucleo_h753zi = 1344};

// The map: cell (x, y) is index 64y + x. The start is (0, 0) and the goal (63, 63).
constexpr uint32_t grid_side = 64;
constexpr uint32_t cell_count = grid_side * grid_side;
constexpr uint32_t grid_seed = 0x9E3779B9;
// A random obstacle where the top byte of the generator is below this: 15% of the cells.
constexpr uint32_t obstacle_threshold = 38;
constexpr int a_star_path_expected = 548;
constexpr uint16_t unvisited = UINT16_MAX;
constexpr uint16_t not_in_heap = UINT16_MAX;
constexpr uint16_t closed = UINT16_MAX - 1;
constexpr Budget a_star_path_64x64_budget{
    .nucleo_f411re = 11285, .raspberry_pi_pico_2 = 6301, .xiao_esp32c3 = 6958, .nrf52840_dk = 17926, .nucleo_h753zi = 1918};

// 12-bit samples around 2000, with a spike to 4095 every 64 samples.
constexpr uint32_t filter_sample_count = 1024;
constexpr uint32_t filter_window = 9;
constexpr uint32_t filter_seed = 0x2545F491;
constexpr uint32_t spike_interval = 64;
constexpr uint16_t spike_value = 4095;
constexpr uint16_t sample_base = 2000;
constexpr int median_filter_expected = 2162767;
constexpr Budget median_filter_1024_samples_budget{
    .nucleo_f411re = 7361, .raspberry_pi_pico_2 = 3737, .xiao_esp32c3 = 2474, .nrf52840_dk = 11122, .nucleo_h753zi = 678};

// The primes below limit: a sieve of Eratosthenes over the odd numbers, one bit each.
uint32_t primes_below(uint32_t limit) {
  uint32_t composite[sieve_words] = {};
  composite[0] |= 1;
  for (uint32_t odd = 3; odd * odd < limit; odd += 2) {
    uint32_t index = odd / 2;
    if ((composite[index / 32] & (1u << (index % 32))) == 0) {
      for (uint32_t multiple = odd * odd; multiple < limit; multiple += 2 * odd) {
        uint32_t multiple_index = multiple / 2;
        composite[multiple_index / 32] |= 1u << (multiple_index % 32);
      }
    }
  }
  uint32_t composite_count = 0;
  for (uint32_t word : composite) {
    composite_count += static_cast<uint32_t>(__builtin_popcount(word));
  }
  return 1 + odd_count - composite_count;
}

uint32_t xorshift32(uint32_t& state) {
  state ^= state << 13;
  state ^= state >> 17;
  state ^= state << 5;
  return state;
}

// The map, the work arrays of A* and the samples: 33 KB, too large for the 16 KB stack.
bool blocked[cell_count];
uint16_t cost_from_start[cell_count];
uint16_t heap[cell_count];
uint16_t heap_position[cell_count];
uint16_t sensor_samples[filter_sample_count];

void make_occupancy_grid() {
  uint32_t state = grid_seed;
  for (uint32_t index = 0; index < cell_count; index++) {
    uint32_t x = index % grid_side, y = index / grid_side;
    bool obstacle = (xorshift32(state) >> 24) < obstacle_threshold;
    if (y % 8 == 7 && y < grid_side - 1) {
      uint32_t gap = (y / 8) % 2 == 0 ? grid_side - 1 : 0;
      blocked[index] = x != gap;
    } else {
      blocked[index] = obstacle && x != 0 && x != grid_side - 1;
    }
  }
}

uint16_t distance_to_goal(uint32_t cell) {
  return static_cast<uint16_t>((grid_side - 1 - cell % grid_side) + (grid_side - 1 - cell / grid_side));
}

uint16_t estimate(uint16_t cell) { return cost_from_start[cell] + distance_to_goal(cell); }

uint32_t a_star_path() {
  memset(cost_from_start, 0xFF, sizeof(cost_from_start));
  memset(heap_position, 0xFF, sizeof(heap_position));
  constexpr uint32_t goal = cell_count - 1;
  uint32_t heap_length = 0;
  cost_from_start[0] = 0;
  heap[0] = 0;
  heap_position[0] = 0;
  heap_length++;
  while (heap_length > 0) {
    uint32_t current = heap[0];
    if (current == goal) {
      return cost_from_start[goal];
    }
    heap_length--;
    heap_position[current] = closed;
    if (heap_length > 0) {
      // Sift the last entry down from the root.
      uint16_t moved = heap[heap_length];
      uint32_t slot = 0;
      for (;;) {
        uint32_t child = 2 * slot + 1;
        if (child >= heap_length) break;
        if (child + 1 < heap_length && estimate(heap[child + 1]) < estimate(heap[child])) child++;
        if (estimate(heap[child]) >= estimate(moved)) break;
        heap[slot] = heap[child];
        heap_position[heap[slot]] = static_cast<uint16_t>(slot);
        slot = child;
      }
      heap[slot] = moved;
      heap_position[moved] = static_cast<uint16_t>(slot);
    }
    uint32_t x = current % grid_side, y = current / grid_side;
    uint32_t neighbors[4];
    uint32_t neighbor_count = 0;
    if (x > 0) neighbors[neighbor_count++] = current - 1;
    if (x + 1 < grid_side) neighbors[neighbor_count++] = current + 1;
    if (y > 0) neighbors[neighbor_count++] = current - grid_side;
    if (y + 1 < grid_side) neighbors[neighbor_count++] = current + grid_side;
    uint16_t next_cost = static_cast<uint16_t>(cost_from_start[current] + 1);
    for (uint32_t index = 0; index < neighbor_count; index++) {
      uint32_t neighbor = neighbors[index];
      if (blocked[neighbor] || heap_position[neighbor] == closed || next_cost >= cost_from_start[neighbor]) continue;
      cost_from_start[neighbor] = next_cost;
      uint32_t slot = heap_position[neighbor] == not_in_heap ? heap_length++ : heap_position[neighbor];
      // Sift up.
      while (slot > 0) {
        uint32_t parent = (slot - 1) / 2;
        if (estimate(heap[parent]) <= estimate(static_cast<uint16_t>(neighbor))) break;
        heap[slot] = heap[parent];
        heap_position[heap[slot]] = static_cast<uint16_t>(slot);
        slot = parent;
      }
      heap[slot] = static_cast<uint16_t>(neighbor);
      heap_position[neighbor] = static_cast<uint16_t>(slot);
    }
  }
  return 0;
}

void make_sensor_samples() {
  uint32_t state = filter_seed;
  for (uint32_t index = 0; index < filter_sample_count; index++) {
    uint16_t noise = static_cast<uint16_t>(xorshift32(state) >> 24);
    sensor_samples[index] = index % spike_interval == 0 ? spike_value : static_cast<uint16_t>(sample_base + noise);
  }
}

uint32_t median_filter_sum(const uint16_t* samples) {
  uint32_t sum = 0;
  for (uint32_t start = 0; start + filter_window <= filter_sample_count; start++) {
    uint16_t window[filter_window];
    memcpy(window, samples + start, sizeof(window));
    for (uint32_t sorted_length = 1; sorted_length < filter_window; sorted_length++) {
      uint16_t value = window[sorted_length];
      uint32_t position = sorted_length;
      while (position > 0 && window[position - 1] > value) {
        window[position] = window[position - 1];
        position--;
      }
      window[position] = value;
    }
    sum += window[filter_window / 2];
  }
  return sum;
}

}  // namespace

int main() {
  Run run{};
  if (!start_run(run)) {
    return 0;
  }
  make_occupancy_grid();
  make_sensor_samples();
  check(run, "primes_below_100000", primes_expected, [] {
    uint32_t limit = primes_limit;
    keep(limit);
    return static_cast<int>(primes_below(limit));
  }, {.budget = primes_below_100000_budget});
  check(run, "a_star_path_64x64", a_star_path_expected, [] {
    keep(blocked);
    return static_cast<int>(a_star_path());
  }, {.budget = a_star_path_64x64_budget});
  check(run, "median_filter_1024_samples", median_filter_expected, [] {
    keep(sensor_samples);
    return static_cast<int>(median_filter_sum(sensor_samples));
  }, {.budget = median_filter_1024_samples_budget});
  finish_run(run);
  return 0;
}
