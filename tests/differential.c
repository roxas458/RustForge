#include <stdio.h>
#include <limits.h>
#include "../examples/arithmetic.c"
_Static_assert(UINT_MAX == 4294967295U, "requires 32-bit unsigned int");
int main(void) {
    unsigned int values[] = {0, 1, 2, 65535, 65536, 2147483648U, UINT_MAX};
    for (unsigned i=0; i<7; ++i)
        for (unsigned j=0; j<7; ++j) {
            unsigned a=values[i], b=values[j];
            printf("%u %u %u %u %u %u\n",rf_add(a,b),rf_sub(a,b),rf_mul(a,b),rf_xor(a,b),rf_local(a,b),rf_control(a,b));
        }
}
