//! 💴️ Writes Thai baht and satang amounts using decimal worksheet rounding.

use super::super::{numeric::{decimal_round, Rounding}, Eval, NUM};

const DIGITS: [&str; 10] = ["ศูนย์", "หนึ่ง", "สอง", "สาม", "สี่", "ห้า", "หก", "เจ็ด", "แปด", "เก้า"];
const PLACES: [&str; 6] = ["", "สิบ", "ร้อย", "พัน", "หมื่น", "แสน"];

pub(super) fn baht_text(value: f64) -> Eval<String> {
    if !value.is_finite() { return Err(NUM); }
    let rounded = decimal_round(value.abs(), 2.0, Rounding::Nearest);
    let decimal = rounded.to_string();
    let (whole, fraction) = decimal.split_once('.').unwrap_or((&decimal, ""));
    let fraction = fraction.trim_end_matches('0');
    let mut result = String::new();
    if value < 0.0 && rounded != 0.0 { result.push_str("ลบ"); }
    if whole != "0" || fraction.is_empty() {
        write_amount(&mut result, whole.as_bytes());
        result.push_str("บาท");
    }
    if fraction.is_empty() {
        result.push_str("ถ้วน");
    } else {
        let bytes = fraction.as_bytes();
        let satang = [bytes[0], bytes.get(1).copied().unwrap_or(b'0')];
        write_amount(&mut result, if satang[0] == b'0' { &satang[1..] } else { &satang });
        result.push_str("สตางค์");
    }
    Ok(result)
}

fn write_amount(result: &mut String, digits: &[u8]) {
    if digits == b"0" { result.push_str(DIGITS[0]); return; }
    for (index, &byte) in digits.iter().enumerate() {
        let remaining = digits.len() - index - 1;
        let place = remaining % PLACES.len();
        let digit = usize::from(byte - b'0');
        if digit != 0 {
            let word = match (place, digit) {
                (1, 1) => "",
                (1, 2) => "ยี่",
                (0, 1) if index > 0 && digits[index - 1] != b'0' => "เอ็ด",
                (_, digit) => DIGITS[digit],
            };
            result.push_str(word);
            result.push_str(PLACES[place]);
        }
        if place == 0 && remaining != 0 { result.push_str("ล้าน"); }
    }
}
