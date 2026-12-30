fn rgb(color: &Value) -> (String, f64) {
    let channel = |index: usize| (number(&color[index]).clamp(0.0, 1.0) * 255.0).round() as u8;
    (format!("#{:02x}{:02x}{:02x}", channel(0), channel(1), channel(2)), color[3].as_f64().unwrap_or(1.0))
}

