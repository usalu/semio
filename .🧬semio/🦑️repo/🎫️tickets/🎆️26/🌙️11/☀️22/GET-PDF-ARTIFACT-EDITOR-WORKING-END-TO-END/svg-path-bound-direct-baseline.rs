struct SvgPoint<'a>(&'a Value);

impl std::fmt::Display for SvgPoint<'_> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "{} {}", number(&self.0[0]), number(&self.0[1]))
    }
}

fn path_data(segments: &Value) -> String {
    use std::fmt::Write;

    let mut data = String::new();
    for segment in segments.as_array().into_iter().flatten() {
        let to = SvgPoint(&segment["to"]);
        let (first, second) = (&segment["ctrl1"], &segment["ctrl2"]);
        let wrote = match segment["kind"].as_str().unwrap_or_default() {
            "move" => write!(&mut data, "M{to}"),
            "close" => data.write_char('Z'),
            _ if first.is_array() && second.is_array() => write!(&mut data, "C{} {} {to}", SvgPoint(first), SvgPoint(second)),
            _ if first.is_array() => write!(&mut data, "Q{} {to}", SvgPoint(first)),
            _ => write!(&mut data, "L{to}"),
        };
        wrote.expect("writing an SVG path to a String");
    }
    data
}

