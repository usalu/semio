    let mut clips = Vec::new();
    if let Some(rect) = layer["clipRect"].as_array() {
        clips.push(format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>", number(&rect[0]), number(&rect[1]), number(&rect[2]), number(&rect[3])));
    }
    for polygon in layer["clipPolygons"].as_array().into_iter().flatten() {
        clips.push(format!("<polygon points=\"{}\"/>", polygon.as_array().into_iter().flatten().map(|point| format!("{},{}", number(&point[0]), number(&point[1]))).collect::<Vec<_>>().join(" ")));
    }
    for path in layer["clipPaths"].as_array().into_iter().flatten() {
        let rule = if path["fillRule"] == "evenodd" { "evenodd" } else { "nonzero" };
        clips.push(format!("<path d=\"{}\" clip-rule=\"{rule}\"/>", path_data(&path["segments"], maximum)?));
    }
    clip_svg_layers(drawn, clips, definitions, next)