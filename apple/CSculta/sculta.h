#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>
bool sculta_usda(const uint8_t *input, size_t length, char **result);
void sculta_string_free(char *result);
