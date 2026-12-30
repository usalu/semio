fn path_data(segments: &Value) -> String {
    let point = |value: &Value| format!("{} {}", number(&value[0]), number(&value[1]));
    let mut data = String::new();
    for segment in segments.as_array().into_iter().flatten() {
        let to = &segment["to"];
        data.push_str(&match segment["kind"].as_str().unwrap_or_default() {
            "move" => format!("M{}", point(to)),
            "close" => "Z".to_string(),
            _ if segment["ctrl1"].is_array() && segment["ctrl2"].is_array() => format!("C{} {} {}", point(&segment["ctrl1"]), point(&segment["ctrl2"]), point(to)),
            _ if segment["ctrl1"].is_array() => format!("Q{} {}", point(&segment["ctrl1"]), point(to)),
            _ => format!("L{}", point(to)),
        });
    }
    data
}
