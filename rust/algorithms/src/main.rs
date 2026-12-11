//! Plain code with no library: the primes below 100 000, an A* path across a 64×64 grid map,
//! and a median filter of noisy sensor samples.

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
const PRIMES_BELOW_100000_BUDGET: Budget = Budget {
    nucleo_f411re: 12076,
    raspberry_pi_pico_2: 6507,
    xiao_esp32c3: 7152,
    nrf52840_dk: 18587,
    nucleo_h753zi: 1479,
};

/// The map: cell `(x, y)` is index `64y + x`. The start is `(0, 0)` and the goal `(63, 63)`.
const GRID_SIDE: usize = 64;
const CELL_COUNT: usize = GRID_SIDE * GRID_SIDE;
const GRID_SEED: u32 = 0x9E37_79B9;
/// A random obstacle where the top byte of the generator is below this: 15% of the cells.
const OBSTACLE_THRESHOLD: u32 = 38;
const A_STAR_PATH_EXPECTED: u32 = 548;
const UNVISITED: u16 = u16::MAX;
const NOT_IN_HEAP: u16 = u16::MAX;
const CLOSED: u16 = u16::MAX - 1;
const A_STAR_PATH_64X64_BUDGET: Budget = Budget {
    nucleo_f411re: 13131,
    raspberry_pi_pico_2: 7679,
    xiao_esp32c3: 7162,
    nrf52840_dk: 22104,
    nucleo_h753zi: 2165,
};

/// 12-bit samples around 2000, with a spike to 4095 every 64 samples.
const FILTER_SAMPLE_COUNT: usize = 1024;
const FILTER_WINDOW: usize = 9;
const FILTER_SEED: u32 = 0x2545_F491;
const SPIKE_INTERVAL: usize = 64;
const SPIKE_VALUE: u16 = 4095;
const SAMPLE_BASE: u16 = 2000;
const MEDIAN_FILTER_EXPECTED: u32 = 2_162_767;
const MEDIAN_FILTER_1024_SAMPLES_BUDGET: Budget = Budget {
    nucleo_f411re: 2033,
    raspberry_pi_pico_2: 1092,
    xiao_esp32c3: 1015,
    nrf52840_dk: 3125,
    nucleo_h753zi: 451,
};

// The inputs and the A* arrays are statics: with the 6 KB sieve frame, they don't fit in the 16 KB
// stack.
static mut OCCUPANCY_GRID: [bool; CELL_COUNT] = [false; CELL_COUNT];
static mut SENSOR_SAMPLES: [u16; FILTER_SAMPLE_COUNT] = [0; FILTER_SAMPLE_COUNT];
static mut A_STAR_WORKSPACE: AStarWorkspace = AStarWorkspace {
    cost_from_start: [0; CELL_COUNT],
    heap: [0; CELL_COUNT],
    heap_position: [0; CELL_COUNT],
};

fn main() {
    let Some(mut run) = hilshare_run::start!(Console::writer()) else {
        return;
    };
    // SAFETY: `main` makes the one reference to each static, and a Tock process has one thread.
    let (blocked, workspace, samples) = unsafe {
        (
            &mut *core::ptr::addr_of_mut!(OCCUPANCY_GRID),
            &mut *core::ptr::addr_of_mut!(A_STAR_WORKSPACE),
            &mut *core::ptr::addr_of_mut!(SENSOR_SAMPLES),
        )
    };
    fill_occupancy_grid(blocked);
    fill_sensor_samples(samples);
    let (blocked, samples) = (&*blocked, &*samples);
    run.check("primes_below_100000")
        .budget(PRIMES_BELOW_100000_BUDGET)
        .expect(PRIMES_EXPECTED, || primes_below(black_box(PRIMES_LIMIT)));
    run.check("a_star_path_64x64")
        .budget(A_STAR_PATH_64X64_BUDGET)
        .expect(A_STAR_PATH_EXPECTED, || {
            a_star_path(black_box(blocked), workspace)
        });
    run.check("median_filter_1024_samples")
        .budget(MEDIAN_FILTER_1024_SAMPLES_BUDGET)
        .expect(MEDIAN_FILTER_EXPECTED, || {
            median_filter_sum(black_box(samples))
        });
    run.finish();
}

/// The primes below `limit`: a sieve of Eratosthenes over the odd numbers, one bit each.
/// Each task is `inline(never)`, so its arrays live in its own frame, not in the one of `main`.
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

fn xorshift32(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

fn fill_occupancy_grid(blocked: &mut [bool; CELL_COUNT]) {
    let mut state = GRID_SEED;
    for (index, cell) in blocked.iter_mut().enumerate() {
        let (x, y) = (index % GRID_SIDE, index / GRID_SIDE);
        let obstacle = xorshift32(&mut state) >> 24 < OBSTACLE_THRESHOLD;
        *cell = if y % 8 == 7 && y < GRID_SIDE - 1 {
            let gap = if (y / 8) % 2 == 0 { GRID_SIDE - 1 } else { 0 };
            x != gap
        } else {
            obstacle && x != 0 && x != GRID_SIDE - 1
        };
    }
}

/// The work arrays of A*, 24 KB: too large for the 16 KB stack, so they are a static.
struct AStarWorkspace {
    cost_from_start: [u16; CELL_COUNT],
    heap: [u16; CELL_COUNT],
    heap_position: [u16; CELL_COUNT],
}

fn distance_to_goal(cell: usize) -> u16 {
    ((GRID_SIDE - 1 - cell % GRID_SIDE) + (GRID_SIDE - 1 - cell / GRID_SIDE)) as u16
}

fn a_star_path(blocked: &[bool; CELL_COUNT], workspace: &mut AStarWorkspace) -> u32 {
    let AStarWorkspace {
        cost_from_start,
        heap,
        heap_position,
    } = workspace;
    cost_from_start.fill(UNVISITED);
    heap_position.fill(NOT_IN_HEAP);
    let estimate = |cost_from_start: &[u16; CELL_COUNT], cell: u16| {
        cost_from_start[usize::from(cell)] + distance_to_goal(usize::from(cell))
    };
    let goal = CELL_COUNT - 1;
    let mut heap_length = 0usize;
    cost_from_start[0] = 0;
    heap[0] = 0;
    heap_position[0] = 0;
    heap_length += 1;
    while heap_length > 0 {
        let current = usize::from(heap[0]);
        if current == goal {
            return u32::from(cost_from_start[goal]);
        }
        heap_length -= 1;
        heap_position[current] = CLOSED;
        if heap_length > 0 {
            // Sift the last entry down from the root.
            let moved = heap[heap_length];
            let mut slot = 0;
            loop {
                let mut child = 2 * slot + 1;
                if child >= heap_length {
                    break;
                }
                if child + 1 < heap_length
                    && estimate(cost_from_start, heap[child + 1])
                        < estimate(cost_from_start, heap[child])
                {
                    child += 1;
                }
                if estimate(cost_from_start, heap[child]) >= estimate(cost_from_start, moved) {
                    break;
                }
                heap[slot] = heap[child];
                heap_position[usize::from(heap[slot])] = slot as u16;
                slot = child;
            }
            heap[slot] = moved;
            heap_position[usize::from(moved)] = slot as u16;
        }
        let (x, y) = (current % GRID_SIDE, current / GRID_SIDE);
        let neighbors = [
            (x > 0).then(|| current - 1),
            (x + 1 < GRID_SIDE).then(|| current + 1),
            (y > 0).then(|| current - GRID_SIDE),
            (y + 1 < GRID_SIDE).then(|| current + GRID_SIDE),
        ];
        let next_cost = cost_from_start[current] + 1;
        for neighbor in neighbors.into_iter().flatten() {
            if blocked[neighbor]
                || heap_position[neighbor] == CLOSED
                || next_cost >= cost_from_start[neighbor]
            {
                continue;
            }
            cost_from_start[neighbor] = next_cost;
            let mut slot = if heap_position[neighbor] == NOT_IN_HEAP {
                heap_length += 1;
                heap_length - 1
            } else {
                usize::from(heap_position[neighbor])
            };
            // Sift up.
            while slot > 0 {
                let parent = (slot - 1) / 2;
                if estimate(cost_from_start, heap[parent])
                    <= estimate(cost_from_start, neighbor as u16)
                {
                    break;
                }
                heap[slot] = heap[parent];
                heap_position[usize::from(heap[slot])] = slot as u16;
                slot = parent;
            }
            heap[slot] = neighbor as u16;
            heap_position[neighbor] = slot as u16;
        }
    }
    0
}

fn fill_sensor_samples(samples: &mut [u16; FILTER_SAMPLE_COUNT]) {
    let mut state = FILTER_SEED;
    for (index, sample) in samples.iter_mut().enumerate() {
        let noise = (xorshift32(&mut state) >> 24) as u16;
        *sample = if index % SPIKE_INTERVAL == 0 {
            SPIKE_VALUE
        } else {
            SAMPLE_BASE + noise
        };
    }
}

fn median_filter_sum(samples: &[u16; FILTER_SAMPLE_COUNT]) -> u32 {
    let mut sum = 0u32;
    for start in 0..=FILTER_SAMPLE_COUNT - FILTER_WINDOW {
        let mut window = [0u16; FILTER_WINDOW];
        window.copy_from_slice(&samples[start..start + FILTER_WINDOW]);
        for sorted_length in 1..FILTER_WINDOW {
            let value = window[sorted_length];
            let mut position = sorted_length;
            while position > 0 && window[position - 1] > value {
                window[position] = window[position - 1];
                position -= 1;
            }
            window[position] = value;
        }
        sum += u32::from(window[FILTER_WINDOW / 2]);
    }
    sum
}
