fn svg_gradient(fill: &Value, stops: &[Value], id: usize, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;

    let mut output = SvgBuffer { maximum, ..Default::default() };
    let result = (|| -> std::fmt::Result {
        write!(&mut output, "<linearGradient id=\"g{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\">", number(&fill["x1"]), number(&fill["y1"]), number(&fill["x2"]), number(&fill["y2"]))?;
        for stop in stops {
            let (color, alpha) = rgb(&stop["color"]);
            write!(&mut output, "<stop offset=\"{}\" stop-color=\"{}\" stop-opacity=\"{alpha}\"/>", number(&stop["offset"]), color)?;
        }
        output.write_str("</linearGradient>")
    })();
    result.map_err(|_| output.failure.take().unwrap_or_else(|| fault("the SVG gradient could not be collected")))?;
    Ok(output.output)
}
