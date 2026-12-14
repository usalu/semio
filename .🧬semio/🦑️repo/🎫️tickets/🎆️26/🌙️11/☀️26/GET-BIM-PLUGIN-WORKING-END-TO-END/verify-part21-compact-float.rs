fn fixed_from_scientific(text: &str) -> String {
    let (mantissa, exponent) = text.split_once('e').unwrap();
    let exponent: i32 = exponent.parse().unwrap();
    let negative = mantissa.starts_with('-');
    let mantissa = mantissa.trim_start_matches('-');
    let digits: String = mantissa.chars().filter(|&ch| ch != '.').collect();
    let mut result = String::new();
    if negative { result.push('-'); }
    let point = exponent + 1;
    if point <= 0 {
        result.push_str("0.");
        result.extend(std::iter::repeat_n('0', (-point) as usize));
        result.push_str(&digits);
    } else {
        let point = point as usize;
        let split = point.min(digits.len());
        result.push_str(&digits[..split]);
        if point < digits.len() {
            result.push('.');
            result.push_str(&digits[split..]);
        } else {
            result.extend(std::iter::repeat_n('0', point - split));
        }
    }
    result
}

fn main() {
    let mut count = 0;
    let mut max_scientific = 0;
    let mut max_display = 0;
    let mut verify = |value: f64| {
        if !value.is_finite() { return; }
        let scientific = format!("{value:e}");
        let display = value.to_string();
        assert_eq!(fixed_from_scientific(&scientific), display, "bits {:016x}", value.to_bits());
        count += 1;
        max_scientific = max_scientific.max(scientific.len());
        max_display = max_display.max(display.len());
    };
    for value in [0.0, -0.0, 0.1, -0.1, 1.0, f64::MAX, f64::MIN, f64::MIN_POSITIVE, f64::from_bits(1), -f64::from_bits(1)] { verify(value); }
    let mut bits = 0x9e3779b97f4a7c15u64;
    for _ in 0..100_000 {
        bits ^= bits << 13;
        bits ^= bits >> 7;
        bits ^= bits << 17;
        verify(f64::from_bits(bits));
    }
    println!("compared {count} finite values, longest scientific {max_scientific}, longest Display {max_display}");
}
