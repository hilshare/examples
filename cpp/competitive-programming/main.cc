// Three problems with fixed inputs: the primes below 100 000, an edit distance, and the solutions
// of 8 queens.

#include "hilshare/run.h"

namespace {

constexpr uint32_t primes_limit = 100000;
constexpr int primes_expected = 9592;
// Index i is the odd number 2i + 1.
constexpr uint32_t odd_count = primes_limit / 2;
constexpr uint32_t sieve_words = (odd_count + 31) / 32;

constexpr char edit_source[] = "the quick brown fox jumps over the lazy dog while five boxing wizards jump quickly past the sleeping cat";
constexpr char edit_target[] = "a quick brown dog jumps over the lazy fox as five boxing wizards jumped quickly by the sleepy black cat";
constexpr uint32_t edit_source_length = sizeof(edit_source) - 1;
constexpr uint32_t edit_target_length = sizeof(edit_target) - 1;
constexpr int edit_distance_expected = 25;

constexpr uint32_t queens = 8;
constexpr int eight_queens_expected = 92;
constexpr Budget primes_below_100000_budget{
    .nucleo_f411re = 10417, .raspberry_pi_pico_2 = 5826, .xiao_esp32c3 = 6988, .nrf52840_dk = 16358, .nucleo_h753zi = 1353};
constexpr Budget edit_distance_budget{
    .nucleo_f411re = 2970, .raspberry_pi_pico_2 = 1694, .xiao_esp32c3 = 2459, .nrf52840_dk = 4681, .nucleo_h753zi = 417};
constexpr Budget eight_queens_budget{
    .nucleo_f411re = 1096, .raspberry_pi_pico_2 = 666, .xiao_esp32c3 = 647, .nrf52840_dk = 1710, .nucleo_h753zi = 152};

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

// The Levenshtein distance, with one row: row[j] is the distance of the first i source bytes
// to the first j target bytes.
uint32_t edit_distance(const char* source, uint32_t source_length, const char* target,
                       uint32_t target_length) {
  uint16_t row[edit_target_length + 1];
  for (uint32_t column = 0; column <= target_length; column++) {
    row[column] = static_cast<uint16_t>(column);
  }
  for (uint32_t source_index = 0; source_index < source_length; source_index++) {
    uint16_t diagonal = row[0];
    row[0] = static_cast<uint16_t>(source_index + 1);
    for (uint32_t column = 0; column < target_length; column++) {
      uint16_t above = row[column + 1];
      uint16_t substitution = diagonal + (source[source_index] != target[column] ? 1 : 0);
      uint16_t insertion = row[column] + 1;
      uint16_t deletion = above + 1;
      uint16_t best = substitution < insertion ? substitution : insertion;
      row[column + 1] = best < deletion ? best : deletion;
      diagonal = above;
    }
  }
  return row[target_length];
}

// The placements of the remaining queens, one for each row. Each mask has one bit for each
// column that a queen above attacks.
uint32_t queen_placements(uint32_t columns, uint32_t diagonals, uint32_t anti_diagonals, uint32_t full) {
  if (columns == full) {
    return 1;
  }
  uint32_t free_columns = full & ~(columns | diagonals | anti_diagonals);
  uint32_t count = 0;
  while (free_columns != 0) {
    uint32_t column = free_columns & (0u - free_columns);
    free_columns &= free_columns - 1;
    count += queen_placements(columns | column, (diagonals | column) << 1, (anti_diagonals | column) >> 1, full);
  }
  return count;
}

}  // namespace

int main() {
  Run run{};
  if (!start_run(run)) {
    return 0;
  }
  check(run, "primes_below_100000", primes_expected, [] {
    uint32_t limit = primes_limit;
    keep(limit);
    return static_cast<int>(primes_below(limit));
  }, {.budget = primes_below_100000_budget});
  check(run, "edit_distance", edit_distance_expected, [] {
    const char* source = edit_source;
    const char* target = edit_target;
    keep(source);
    keep(target);
    return static_cast<int>(edit_distance(source, edit_source_length, target, edit_target_length));
  }, {.budget = edit_distance_budget});
  check(run, "eight_queens", eight_queens_expected, [] {
    uint32_t full = (1u << queens) - 1;
    keep(full);
    return static_cast<int>(queen_placements(0, 0, 0, full));
  }, {.budget = eight_queens_budget});
  finish_run(run);
  return 0;
}
