//! 🏛️ Converts between numbers and Roman numeral text.

use super::super::{finite, Eval, Val, VALUE};

const ROMAN: [(u32, char); 7] = [(1, 'I'), (5, 'V'), (10, 'X'), (50, 'L'), (100, 'C'), (500, 'D'), (1000, 'M')];

pub(super) fn format(number: f64, form: u32) -> Eval<String> {
    if !(0.0..4000.0).contains(&number) || form > 4 {
        return Err(VALUE);
    }
    let mut remainder = number as u32;
    let mut output = String::new();
    for index in (0_usize..ROMAN.len()).rev() {
        let (place, symbol) = ROMAN[index];
        while remainder >= place {
            output.push(symbol);
            remainder -= place;
        }
        if index == 0 {
            continue;
        }
        let classic_subtractor = (index - 1) / 2 * 2;
        for previous in classic_subtractor.saturating_sub(form as usize)..=classic_subtractor {
            let (discount, subtractor) = ROMAN[previous];
            let unit = place - discount;
            if remainder >= unit {
                output.push(subtractor);
                output.push(symbol);
                remainder -= unit;
                break;
            }
        }
    }
    Ok(output)
}

pub(super) fn parse(text: &str) -> Eval<Val> {
    let text = text.trim();
    if text.len() > 255 {
        return Err(VALUE);
    }
    let (body, sign) = text.strip_prefix('-').map_or((text, 1), |body| (body, -1));
    if sign < 0 && body.is_empty() {
        return Err(VALUE);
    }
    let (mut value, mut largest) = (0_i32, 0_i32);
    for letter in body.chars().rev() {
        let letter = letter.to_ascii_uppercase();
        let digit = ROMAN.iter().find(|(_, symbol)| *symbol == letter).ok_or(VALUE)?.0 as i32;
        value += if digit < largest { -digit } else { digit };
        largest = largest.max(digit);
    }
    finite(f64::from(value * sign))
}
