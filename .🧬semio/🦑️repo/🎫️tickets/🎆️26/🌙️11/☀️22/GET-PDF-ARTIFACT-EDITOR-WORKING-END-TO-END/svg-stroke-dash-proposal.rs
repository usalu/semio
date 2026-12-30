fn svg_stroke_dash(dash: &[Value], offset: &Value, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;

    let mut output = SvgBuffer { maximum, ..Default::default() };
    let result = (|| -> std::fmt::Result {
        output.write_str(" stroke-dasharray=\"")?;
        for (index, value) in dash.iter().enumerate() {
            if index != 0 { output.write_char(' ')?; }
            write!(&mut output, "{}", number(value))?;
        }
        write!(&mut output, "\" stroke-dashoffset=\"{}\"", number(offset))
    })();
    result.map_err(|_| output.failure.take().unwrap_or_else(|| fault("the SVG stroke could not be collected")))?;
    Ok(output.output)
}
