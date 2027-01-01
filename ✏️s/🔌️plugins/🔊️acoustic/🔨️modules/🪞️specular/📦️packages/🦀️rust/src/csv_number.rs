//! 🔢️ Portable numeric cells shared by native listening reports.

pub(super) fn csv_number(output: &mut String, value: f64) {
    use std::fmt::Write;
    if value == 0.0 {
        output.push('0');
    } else if (1e-6..1e21).contains(&value.abs()) {
        write!(output, "{value}").expect("writing to a String");
    } else {
        write!(output, "{value:e}").expect("writing to a String");
    }
}
