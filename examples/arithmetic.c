unsigned int rf_add(unsigned int a, unsigned int b) { return a + b; }
unsigned int rf_sub(unsigned int a, unsigned int b) { return a - b; }
unsigned int rf_mul(unsigned int a, unsigned int b) { return a * b; }
unsigned int rf_xor(unsigned int a, unsigned int b) { return a ^ b; }
unsigned int rf_local(unsigned int a, unsigned int b) { unsigned int sum = a + b; unsigned int product = sum * b; return product; }
unsigned int rf_control(unsigned int a, unsigned int b) {
    unsigned int result = a;
    if (a < b) { unsigned int result2 = b - a; result = result2; }
    else { result = a - b; }
    unsigned int i = 0U;
    while (i < 3U) { result = result + b; i = i + 1U; }
    return result;
}
