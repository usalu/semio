for tag, d in (("fem2d","◻️2d"),("fem3d","🧊️3d")):
    base=f"C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/{d}/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/"
    f=base+"🧮️set-analysis-settings/🧪️tests/🔬️unit/🦀️.rs"
    s=open(f,encoding='utf-8').read()
    old=f'''value: Some("-1".into()), ..Default::default() }}), "{tag}.analysis.invalid");'''
    assert s.count(old)==1,(f,s.count(old))
    new=f'''value: Some("-1".into()), ..Default::default() }}), "{tag}.analysis.range");
    assert_eq!(code(SetAnalysisSettings {{ field: Some("maxIterations".into()), value: Some("0".into()), ..Default::default() }}), "{tag}.analysis.range");'''
    s=s.replace(old,new)
    open(f,'w',encoding='utf-8').write(s)
    f=base+"🕸️set-mesh-settings/🧪️tests/🔬️unit/🦀️.rs"
    s=open(f,encoding='utf-8').read()
    old=f'''    refused(SetMeshSettings {{ field: Some("adaptive.passGrowth".into()), value: Some("0".into()), ..Default::default() }});\n'''
    assert s.count(old)==1,(f,s.count(old))
    s=s.replace(old,"")
    marker="#[test]\nfn set_mesh_settings_refuses_unknown_fields_values_and_empty_requests_and_ignores_the_unchanged()"
    assert s.count(marker)==1,(f,'marker')
    add=f'''/// 🛡️ LAW: a value typed into a panel row outside its range is refused with the row's own range in the notice, and the notice carries the field, the value and the range of both languages.
#[test]
fn a_named_field_outside_its_range_is_refused_with_its_range_and_stays_whole_for_counts() {{
    let demo = demo();
    for (field, value, range) in [("adaptive.passGrowth", "0", "[1, 64]"), ("adaptive.targetError", "100", "(0, 100)"), ("adaptive.targetError", "0", "(0, 100)"), ("adaptive.maxIterations", "11", "[1, 10] \\u{{2229}} \\u{{2124}}"), ("adaptive.maxIterations", "2.5", "[1, 10] \\u{{2229}} \\u{{2124}}"), ("smoothingIterations", "21", "[0, 20] \\u{{2229}} \\u{{2124}}")] {{
        let fault = emit(&demo, SetMeshSettings {{ field: Some(field.into()), value: Some(value.into()), ..Default::default() }}).err().expect("the value is refused");
        assert_eq!(fault.code.as_str(), "{tag}.mesh.range");
        let params: Vec<_> = fault.params.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
        assert_eq!(params, [("field", field), ("value", value), ("range", range)]);
    }}
    assert!(emit(&demo, SetMeshSettings {{ field: Some("adaptive.maxIterations".into()), value: Some("10".into()), ..Default::default() }}).is_ok());
}}

'''
    s=s.replace(marker,add+marker)
    open(f,'w',encoding='utf-8').write(s)
