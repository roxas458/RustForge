include!(concat!(env!("RF_GENERATED_DIR"), "/functions.rs"));
fn main() {
    let values = [0u32, 1, 2, 65535, 65536, 2147483648, u32::MAX];
    for a in values {
        for b in values {
            println!("{} {} {} {} {} {}",rf_add(a,b),rf_sub(a,b),rf_mul(a,b),rf_xor(a,b),rf_local(a,b),rf_control(a,b));
        }
    }
}
