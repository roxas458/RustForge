unsigned int rf_add(unsigned int a, unsigned int b) { return a + b; }
unsigned int rf_sub(unsigned int a, unsigned int b) { return a - b; }
unsigned int rf_mul(unsigned int a, unsigned int b) { return a * b; }
unsigned int rf_xor(unsigned int a, unsigned int b) { return a ^ b; }
unsigned int rf_local(unsigned int a, unsigned int b) { unsigned int sum = a + b; unsigned int product = sum * b; return product; }
