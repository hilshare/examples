/* The Mbed TLS configuration of this example: SHA-256 and AES only. A different name from
 * mbedtls_config.h, because Mbed TLS finds its own file of that name first. */
#define MBEDTLS_SHA256_C
#define MBEDTLS_AES_C
/* The AES tables in flash. Without this, the first AES call builds them in RAM, inside the
 * timed section. */
#define MBEDTLS_AES_ROM_TABLES
