use super::{DecimalF64, LONG_SCRATCH, PREFIX_DIGITS};
use serde_json::Value;

fn validate(input: &str, german: bool, expected: &Value) {
    let mut streaming = DecimalF64::new(german);
    for byte in input.bytes() { streaming.accept(byte); }
    let streamed = streaming.finish().map(f64::to_bits);
    let expected = expected.as_str().map(|bits| u64::from_str_radix(bits, 16).unwrap());
    assert_eq!(streamed, expected, "streamed decimal {input:?}");
    let native = if german && input.contains('.') { None }
        else { input.replace(',', if german { "." } else { "," }).parse::<f64>().ok().filter(|n| n.is_finite()).map(f64::to_bits) };
    assert_eq!(native, expected, "native decimal {input:?}");
    assert!(streaming.finish_copy_demand() <= LONG_SCRATCH);
    assert!(streaming.finish_work_demand() <= LONG_SCRATCH as u64 + 8 * PREFIX_DIGITS as u64 + 32);
}

fn boundary_text(coefficient: &str, exponent: i32, places: usize, bias: i32, negative: bool) -> String {
    let mut number: Vec<u8> = coefficient.bytes().rev().map(|d| d - b'0').collect();
    let multiplier = if exponent < 0 { 5 } else { 2 };
    for _ in 0..exponent.unsigned_abs() {
        let mut carry = 0;
        for digit in &mut number {
            let item = *digit * multiplier + carry;
            *digit = item % 10;
            carry = item / 10;
        }
        if carry != 0 { number.push(carry); }
    }
    let mut precision = vec![0; places];
    precision.extend(number);
    if bias > 0 { precision[0] = 1; }
    else if bias < 0 {
        let first = precision.iter().position(|&digit| digit != 0).unwrap();
        precision[..first].fill(9);
        precision[first] -= 1;
    }
    let digits: String = precision.iter().rev().map(|&d| char::from(b'0' + d)).collect();
    let scale = i64::from(exponent.min(0)) - places as i64;
    let sign = if negative { "-" } else { "" };
    format!("{sign}{digits}e{scale}")
}

#[test]
fn streamed_decimal_matches_native_syntax_and_exact_binary_boundaries() {
    let law: Value = serde_json::from_str(include_str!("clipboard-decimal-law.json")).unwrap();
    assert_eq!(law["significantPrefixDigits"].as_u64().unwrap() as usize, PREFIX_DIGITS);
    for case in law["syntax"].as_array().unwrap() {
        validate(case[0].as_str().unwrap(), case[1].as_bool().unwrap(), &case[2]);
    }
    for case in law["roundingBoundaries"].as_array().unwrap() {
        let coefficient = case["coefficient"].as_str().unwrap();
        let exponent = case["binaryExponent"].as_i64().unwrap() as i32;
        let places = case["extraDecimalPlaces"].as_u64().unwrap() as usize;
        let negative = case["negative"].as_bool().unwrap();
        for (bias, key) in [(-1, "below"), (0, "exact"), (1, "above")] {
            validate(&boundary_text(coefficient, exponent, places, bias, negative), false, &case[key]);
        }
    }
    for case in law["compensated"].as_array().unwrap() {
        let zero = "0".repeat(case["zeroCount"].as_u64().unwrap() as usize);
        let text = format!("{}{zero}{}", case["prefix"].as_str().unwrap(), case["suffix"].as_str().unwrap());
        validate(&text, case["german"].as_bool().unwrap_or(false), &case["bits"]);
    }
}
