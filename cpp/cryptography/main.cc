// SHA-256 and AES-128 of Mbed TLS, against FIPS test vectors and a 4096-byte buffer.

#include <mbedtls/aes.h>
#include <mbedtls/sha256.h>
#include <string.h>

#include "hilshare/run.h"

namespace {

// Bytes, printed as lowercase hexadecimal with no separator.
template <size_t length>
struct Bytes {
  uint8_t value[length];
};

template <size_t length>
bool operator==(const Bytes<length>& left, const Bytes<length>& right) {
  return memcmp(left.value, right.value, length) == 0;
}

// The answer text of a Bytes answer. report() of hilshare/run.h finds it by argument-dependent lookup.
template <size_t length>
void format_answer(char (&printed)[answer_size], Bytes<length> answer) {
  static_assert(2 * length < answer_size, "two characters for each byte, and the terminator");
  for (size_t index = 0; index < length; index++) {
    snprintf(printed + 2 * index, 3, "%02x", answer.value[index]);
  }
}

constexpr uint32_t buffer_length = 4096;
constexpr uint8_t key[16] = {0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
                             0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f};
constexpr uint8_t fips197_plaintext[16] = {0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77,
                                           0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff};
constexpr Bytes<16> fips197_ciphertext{{0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30,
                                        0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4, 0xc5, 0x5a}};
constexpr Bytes<32> sha256_abc{{0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40,
                                0xde, 0x5d, 0xae, 0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17,
                                0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00, 0x15, 0xad}};
constexpr Bytes<32> sha256_buffer{{0xd4, 0x1d, 0x43, 0x8c, 0x37, 0x91, 0x10, 0xc7, 0xf7, 0xb2, 0xc5,
                                   0x61, 0xb1, 0xf0, 0x4f, 0x26, 0xc1, 0xb4, 0x54, 0x91, 0x10, 0x79,
                                   0x1f, 0x8e, 0x02, 0x2f, 0x48, 0x97, 0x42, 0x80, 0xc1, 0x3e}};
constexpr Bytes<16> aes128_buffer_last_block{{0x08, 0x1a, 0x4a, 0xfd, 0x56, 0x27, 0xe2, 0x0c,
                                              0xf0, 0x6b, 0x36, 0x81, 0x2c, 0x68, 0x29, 0xe9}};
constexpr Budget sha256_abc_budget{
    .nucleo_f411re = 105, .raspberry_pi_pico_2 = 89, .xiao_esp32c3 = 66, .nrf52840_dk = 164, .nucleo_h753zi = 13};
constexpr Budget sha256_4096_bytes_budget{
    .nucleo_f411re = 4172, .raspberry_pi_pico_2 = 2508, .xiao_esp32c3 = 2991, .nrf52840_dk = 6480, .nucleo_h753zi = 460};
constexpr Budget aes128_fips197_budget{
    .nucleo_f411re = 22, .raspberry_pi_pico_2 = 25, .xiao_esp32c3 = 8, .nrf52840_dk = 34, .nucleo_h753zi = 3};
constexpr Budget aes128_4096_bytes_budget{
    .nucleo_f411re = 5215, .raspberry_pi_pico_2 = 2143, .xiao_esp32c3 = 2421, .nrf52840_dk = 8301, .nucleo_h753zi = 468};

// buffer[index] = (index × 31 + 7) mod 256.
uint8_t buffer[buffer_length];
mbedtls_aes_context cipher;

// A copy of buffer, which the AES check encrypts in place.
struct Buffer {
  uint8_t value[buffer_length];
};

}  // namespace

int main() {
  Run run{};
  if (!start_run(run)) {
    return 0;
  }
  for (uint32_t index = 0; index < buffer_length; index++) {
    buffer[index] = static_cast<uint8_t>(index * 31 + 7);
  }
  mbedtls_aes_init(&cipher);
  mbedtls_aes_setkey_enc(&cipher, key, 128);

  check(run, "sha256_abc", sha256_abc, [] {
    const unsigned char* input = reinterpret_cast<const unsigned char*>("abc");
    keep(input);
    Bytes<32> digest{};
    mbedtls_sha256(input, 3, digest.value, 0);
    return digest;
  }, {.budget = sha256_abc_budget});
  check(run, "sha256_4096_bytes", sha256_buffer, [] {
    keep(buffer);
    Bytes<32> digest{};
    mbedtls_sha256(buffer, buffer_length, digest.value, 0);
    return digest;
  }, {.budget = sha256_4096_bytes_budget});
  check(run, "aes128_fips197", fips197_ciphertext, [] {
    Bytes<16> block{};
    memcpy(block.value, fips197_plaintext, 16);
    keep(block);
    mbedtls_aes_crypt_ecb(&cipher, MBEDTLS_AES_ENCRYPT, block.value, block.value);
    return block;
  }, {.budget = aes128_fips197_budget});
  check_with_setup(
      run, "aes128_4096_bytes", aes128_buffer_last_block,
      [] {
        Buffer copy;
        memcpy(copy.value, buffer, buffer_length);
        return copy;
      },
      [](Buffer& copy) {
        keep(copy);
        for (uint32_t offset = 0; offset < buffer_length; offset += 16) {
          mbedtls_aes_crypt_ecb(&cipher, MBEDTLS_AES_ENCRYPT, copy.value + offset, copy.value + offset);
        }
        Bytes<16> last_block{};
        memcpy(last_block.value, copy.value + buffer_length - 16, 16);
        return last_block;
      },
      {.budget = aes128_4096_bytes_budget});
  mbedtls_aes_free(&cipher);
  finish_run(run);
  return 0;
}
