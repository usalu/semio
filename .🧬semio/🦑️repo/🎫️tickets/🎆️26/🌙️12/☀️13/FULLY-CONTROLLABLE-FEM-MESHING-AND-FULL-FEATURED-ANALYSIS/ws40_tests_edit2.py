B="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/{d}/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🕸️set-mesh-settings/🧪️tests/🔬️unit/🦀️.rs"
f2=B.format(d="◻️2d")
s=open(f2,encoding='utf-8').read()
old='''        let params: Vec<_> = fault.params.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
        assert_eq!(params, [("field", field), ("value", value), ("range", range)]);'''
new='''        let params = fault.params.as_ref().expect("the notice names its placeholders");
        assert_eq!((params.get("field"), params.get("value"), params.get("range")), (Some(field), Some(value), Some(range)));'''
assert s.count(old)==1
s=s.replace(old,new)
old='value: Some("-3".into()), ..Default::default() })), "fem2d.mesh.value");'
assert s.count(old)==1
s=s.replace(old,'value: Some("-3".into()), ..Default::default() })), "fem2d.mesh.range");')
open(f2,'w',encoding='utf-8').write(s)
f3=B.format(d="🧊️3d")
s=open(f3,encoding='utf-8').read()
old='''    refused(SetMeshSettings { field: Some("adaptive.passGrowth".into()), value: Some("0".into()), ..Default::default() });\n'''
assert s.count(old)==1
s=s.replace(old,"")
old='value: Some("-3".into()), ..Default::default() })), "fem3d.mesh.value");'
assert s.count(old)==1
s=s.replace(old,'value: Some("-3".into()), ..Default::default() })), "fem3d.mesh.range");')
marker="#[semio_framework_async_macros::async_test]\nasync fn set_mesh_settings_refuses_unknown_fields_values_and_empty_requests_and_ignores_the_unchanged_3d()"
assert s.count(marker)==1
add='''/// 🛡️ LAW: a value typed into a panel row outside its range is refused with the row's own range in the notice, and the notice carries the field, the value and the range.
#[semio_framework_async_macros::async_test]
async fn a_named_field_outside_its_range_is_refused_with_its_range_and_stays_whole_for_counts_3d() {
    let app = fem3d_demo_app().await;
    let snapshot = app.snapshot().expect("snapshot");
    for (field, value, range) in [("adaptive.passGrowth", "0", "[1, 64]"), ("adaptive.targetError", "100", "(0, 100)"), ("adaptive.targetError", "0", "(0, 100)"), ("adaptive.maxIterations", "11", "[1, 10] \\u{2229} \\u{2124}"), ("adaptive.maxIterations", "2.5", "[1, 10] \\u{2229} \\u{2124}"), ("smoothingIterations", "21", "[0, 20] \\u{2229} \\u{2124}")] {
        let fault = emit(&snapshot, SetMeshSettings { field: Some(field.into()), value: Some(value.into()), ..Default::default() }).err().expect("the value is refused");
        assert_eq!(fault.code.as_str(), "fem3d.mesh.range");
        let params = fault.params.as_ref().expect("the notice names its placeholders");
        assert_eq!((params.get("field"), params.get("value"), params.get("range")), (Some(field), Some(value), Some(range)));
    }
    assert!(emit(&snapshot, SetMeshSettings { field: Some("adaptive.maxIterations".into()), value: Some("10".into()), ..Default::default() }).is_ok());
}

'''
s=s.replace(marker,add+marker)
open(f3,'w',encoding='utf-8').write(s)
