fn svg_clip(maximum: usize, write_clip: impl FnOnce(&mut SvgBuffer) -> std::fmt::Result) -> Result<String, Fault> {
    let mut output = SvgBuffer { maximum, ..Default::default() };
    write_clip(&mut output).map_err(|_| output.failure.take().unwrap_or_else(|| fault("the SVG clip could not be collected")))?;
    Ok(output.output)
}

fn svg_clips(layer: &Value, drawn: String, definitions: &mut String, definitions_start: usize, next: &mut usize, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;

    let used = definitions.len().checked_sub(definitions_start).and_then(|bytes| bytes.checked_add(drawn.len()));
    let mut remaining = used.and_then(|used| maximum.checked_sub(used))
        .ok_or_else(|| refuse(PdfFault::SvgExportLimit, "the SVG export exceeds the download size limit"))?;
    let mut clips = Vec::new();
    if let Some(rect) = layer["clipRect"].as_array() {
        let clip = svg_clip(remaining, |out| write!(out, "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>", number(&rect[0]), number(&rect[1]), number(&rect[2]), number(&rect[3])))?;
        remaining -= clip.len(); clips.push(clip);
    }
    for polygon in layer["clipPolygons"].as_array().into_iter().flatten() {
        let clip = svg_clip(remaining, |out| {
            out.write_str("<polygon points=\"")?;
            for (index, point) in polygon.as_array().into_iter().flatten().enumerate() {
                if index > 0 { out.write_char(' ')?; }
                write!(out, "{},{}", number(&point[0]), number(&point[1]))?;
            }
            out.write_str("\"/>")
        })?;
        remaining -= clip.len(); clips.push(clip);
    }
    for path in layer["clipPaths"].as_array().into_iter().flatten() {
        let rule = if path["fillRule"] == "evenodd" { "evenodd" } else { "nonzero" };
        let data = path_data(&path["segments"], remaining)?;
        let clip = svg_clip(remaining, |out| write!(out, "<path d=\"{data}\" clip-rule=\"{rule}\"/>"))?;
        remaining -= clip.len(); clips.push(clip);
    }
    clip_svg_layers(drawn, clips, definitions, next)
}
