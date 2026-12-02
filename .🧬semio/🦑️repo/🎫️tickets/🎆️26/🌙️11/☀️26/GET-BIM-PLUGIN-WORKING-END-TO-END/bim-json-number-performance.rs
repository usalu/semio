#[path = "../../../../../../../🧰️framework/🔨️modules/🎒️pack/🔤️json/🎯️float-writer/🦀️.rs"]
mod formatter;

use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mode = std::env::args().nth(1).expect("mode");
    let output = io::stdout().lock();
    let mut output = io::BufWriter::new(output);
    if mode == "edges" {
        for case in std::env::args().skip(2) {
            let (width, bits) = case.split_once(':').expect("width:bits");
            let bits = u64::from_str_radix(bits, 16).expect("bits");
            let mut text = formatter::ScalarText::new();
            if width == "32" {
                write_f32(f32::from_bits(bits as u32), &mut text);
            } else {
                write_f64(f64::from_bits(bits), &mut text);
            }
            writeln!(output, "{case} {}", text.text())?;
        }
        return output.flush();
    }
    let mut state = 0x9e3779b97f4a7c15u64;
    let start = std::time::Instant::now();
    for i in 0..1_000_000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let value = if mode == "geometry" {
            ((state >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 200.0
        } else {
            f64::from_bits(state)
        };
        let mut text = formatter::ScalarText::new();
        if i % 2 == 0 || mode == "geometry" {
            write_f64(value, &mut text);
        } else {
            write_f32(f32::from_bits(state as u32), &mut text);
        }
        writeln!(output, "{}", text.text())?;
    }
    output.flush()?;
    eprintln!("{mode}: {:?}", start.elapsed());
    Ok(())
}

fn write_f64(value: f64, text: &mut formatter::ScalarText) {
    formatter::write_float_to(value, text).unwrap();
    #[cfg(bim_zmij_oracle)]
    assert_eq!(text.text(), if value.is_finite() { zmij::Buffer::new().format_finite(value).to_owned() } else { String::from("null") }, "f64 bits {:016x}", value.to_bits());
}

fn write_f32(value: f32, text: &mut formatter::ScalarText) {
    formatter::write_float32_to(value, text).unwrap();
    #[cfg(bim_zmij_oracle)]
    assert_eq!(text.text(), if value.is_finite() { zmij::Buffer::new().format_finite(value).to_owned() } else { String::from("null") }, "f32 bits {:08x}", value.to_bits());
}
