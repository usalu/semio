use super::{decimal_round, Rounding};

fn previous_decimal_round(number: f64, digits: f64, mode: Rounding) -> f64 {
    if number == 0.0 || !number.is_finite() {
        return number;
    }
    let scientific = format!("{:e}", number.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let significant: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let point = i128::from(exponent.parse::<i64>().unwrap_or(0)) + 1;
    let places = i128::from(digits as i64);
    let keep = point + places;
    if keep >= significant.len() as i128 {
        return number;
    }
    let retained: u128 = if keep <= 0 { 0 } else { significant[..keep as usize].parse().unwrap_or(0) };
    let increment = match mode {
        Rounding::Nearest => keep >= 0 && significant.as_bytes()[keep as usize] >= b'5',
        Rounding::TowardZero => false,
        Rounding::AwayFromZero => significant.as_bytes()[keep.max(0) as usize..].iter().any(|&digit| digit != b'0'),
    };
    let rounded = retained + u128::from(increment);
    if rounded == 0 {
        return 0.0_f64.copysign(number);
    }
    format!("{rounded}e{}", -places).parse::<f64>().unwrap_or(f64::INFINITY).copysign(number)
}

#[test]
fn stack_round_matches_previous_decimal_semantics() {
    let modes = [Rounding::Nearest, Rounding::TowardZero, Rounding::AwayFromZero];
    let digits = [-1e20, -324.0, -20.0, -2.0, -1.0, 0.0, 1.0, 2.0, 20.0, 324.0, 1e20];
    let mut bits = 0x1234_5678_9abc_def0u64;
    for number in [0.0, -0.0, 2.5, -2.5, 2.675, -12.39, f64::MIN_POSITIVE, f64::from_bits(1), f64::MAX, f64::INFINITY, f64::NEG_INFINITY, f64::NAN].into_iter().chain((0..10_000).map(|_| { bits ^= bits << 13; bits ^= bits >> 7; bits ^= bits << 17; f64::from_bits(bits) })) {
        for &places in &digits { for &mode in &modes {
            let previous = previous_decimal_round(number, places, mode);
            let expected = if number.is_finite() && !previous.is_finite() { number } else { previous };
            assert_eq!(decimal_round(number, places, mode).to_bits(), expected.to_bits(), "number={number:?} places={places:?}");
        } }
    }
}

#[test]
fn decimal_round_keeps_finite_values_at_the_numeric_boundary() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("decimal-round-boundaries.json")).unwrap();
    for row in fixture.as_array().unwrap() {
        let mode = match row["mode"].as_str().unwrap() {
            "ROUND" => Rounding::Nearest,
            "ROUNDUP" => Rounding::AwayFromZero,
            "ROUNDDOWN" => Rounding::TowardZero,
            name => panic!("unknown rounding operation {name}"),
        };
        let number = row["input"].as_str().unwrap().parse::<f64>().unwrap();
        let digits = row["digits"].as_f64().unwrap();
        let expected = row["expected"].as_str().unwrap().parse::<f64>().unwrap();
        let actual = decimal_round(number, digits, mode);
        assert!(actual.is_finite(), "{row}");
        assert_eq!(actual.to_bits(), expected.to_bits(), "{row}");
    }
}
