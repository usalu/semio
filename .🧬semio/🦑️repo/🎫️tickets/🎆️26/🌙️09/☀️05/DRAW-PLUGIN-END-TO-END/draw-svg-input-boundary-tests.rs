
#[test]
fn staged_svg_intake_hands_real_binding_into_drawing_import() {
    use semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::SvgXmlInput;
    use semio_s_artifact_stdio_svg::schema::snapshot::SvgDocument;
    let fixtures:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let case=&fixtures[0];let source=case["source"].as_str().unwrap();
    let mut input=SvgXmlInput::new(source.into());let mut document:Option<SvgDocument>=None;
    assert!(super::SvgImportJob::from_svg_xml_input(&mut input,&mut document,"import").is_err());
    assert!(document.is_none());
    let mut turns=0;loop{let progress=input.advance(1).unwrap();turns+=1;if progress.ready{break;}}
    assert!(turns>1);input.begin_binding().unwrap();
    assert!(super::SvgImportJob::from_svg_xml_input(&mut input,&mut document,"import").is_err());
    while !input.advance_binding(1).unwrap() {}
    assert!(super::SvgImportJob::from_svg_xml_input(&mut input,&mut document,"").is_err());
    assert!(document.is_none());
    let mut job=super::SvgImportJob::from_svg_xml_input(&mut input,&mut document,"import").unwrap();
    assert!(document.as_ref().unwrap().root.is_none());
    while !job.step(1).unwrap().done {}
    let expected=serde_json::from_value::<semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot>(case["after"].clone()).unwrap();
    assert_eq!(job.take().unwrap(),expected);
    assert!(super::SvgImportJob::from_svg_xml_input(&mut input,&mut document,"import").is_err());
}

#[test]
fn staged_svg_intake_cancellation_and_refusal_keep_owners() {
    use semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::SvgXmlInput;
    use semio_s_artifact_stdio_svg::schema::snapshot::SvgDocument;
    let source=format!("<svg>{}</svg>","<path d=\"M0 0L1 1\"/>".repeat(128));
    let mut input=SvgXmlInput::new(source.clone());input.advance(8).unwrap();input.cancel();
    let mut document:Option<SvgDocument>=None;
    assert!(super::SvgImportJob::from_svg_xml_input(&mut input,&mut document,"import").is_err());
    assert!(document.is_none());assert_eq!(input.take_cancelled_source().unwrap(),source);
    let mut input=SvgXmlInput::new(source);
    while !input.advance(8).unwrap().ready {} input.begin_binding().unwrap();
    assert!(!input.advance_binding(1).unwrap());input.cancel();
    assert!(super::SvgImportJob::from_svg_xml_input(&mut input,&mut document,"import").is_err());
    assert!(document.is_none());
    let mut input=SvgXmlInput::new("<svg width=\"-1\"/>".into());
    while !input.advance(1).unwrap().ready {} input.begin_binding().unwrap();while !input.advance_binding(1).unwrap() {}
    assert!(super::SvgImportJob::from_svg_xml_input(&mut input,&mut document,"import").is_err());
    assert!(document.as_ref().unwrap().root.is_some());
    assert!(super::SvgImportJob::from_svg_xml_input(&mut input,&mut document,"import").is_err());
}
