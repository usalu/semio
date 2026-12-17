#[test]
fn stepped_binding_matches_full_parser_and_cancels() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("binding.json")).unwrap();
    let text = fixture["source"].as_str().unwrap();
    let expected = super::super::parse_svg_xml(text).unwrap();
    let mut input = super::SvgXmlInput::new(text.to_owned());
    while !input.advance(7).unwrap().ready {}
    input.begin_binding().unwrap();
    assert!(input.advance_binding(0).is_err());
    let mut turns = 0;
    while !input.advance_binding(1).unwrap() { turns += 1; }
    assert!(turns > 10);
    assert_eq!(input.take_bound().unwrap(), expected);

    let mut cancelled = super::SvgXmlInput::new(text.to_owned());
    while !cancelled.advance(7).unwrap().ready {}
    cancelled.begin_binding().unwrap();
    assert!(!cancelled.advance_binding(1).unwrap());
    cancelled.cancel();
    assert!(cancelled.advance_binding(1).is_err());
    assert!(cancelled.take_bound().is_err());
}

#[test]
fn path_commands_are_bound_one_at_a_time() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("path-binding.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let path = format!("{}{}", row["prefix"].as_str().unwrap(), row["repeat"].as_str().unwrap().repeat(row["times"].as_u64().unwrap() as usize));
        let source = format!("<svg><path d=\"{}\"/></svg>", path);
        let expected = super::super::parse_svg_xml(&source);
        assert_eq!(expected.is_ok(), row["valid"].as_bool().unwrap());
        let mut input = super::SvgXmlInput::new(source);
        while !input.advance(64).unwrap().ready {}
        input.begin_binding().unwrap();
        let mut turns = 0;
        let result = loop { turns += 1; match input.advance_binding(1) { Ok(true) => break input.take_bound(), Ok(false) => {}, Err(error) => break Err(error) } };
        if row["valid"].as_bool().unwrap() { assert!(turns >= row["count"].as_u64().unwrap() as usize); }
        assert_eq!(result, expected);
    }
}

#[test]
fn cancel_during_a_long_path_never_publishes() {
    let source = format!("<svg><path d=\"M0 0{}\"/></svg>", " L1 1".repeat(4096));
    let mut input = super::SvgXmlInput::new(source);
    while !input.advance(128).unwrap().ready {}
    input.begin_binding().unwrap();
    for _ in 0..100 { assert!(!input.advance_binding(1).unwrap()); }
    input.cancel();
    assert!(input.advance_binding(1).is_err());
    assert!(input.take_bound().is_err());
}
