for tag, d, app in (("fem2d","◻️2d","semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dPlayApp"),("fem3d","🧊️3d","semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dPlayApp")):
    f=f"C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/{d}/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🕸️set-mesh-settings/🧪️tests/🔬️unit/🦀️.rs"
    s=open(f,encoding='utf-8').read()
    old='''        assert_eq!((params.get("field"), params.get("value"), params.get("range")), (Some(field), Some(value), Some(range)));\n'''
    assert s.count(old)==1
    new=old+f'''        let table = semio_framework::fault_notice_definitions(<{app} as semio_plugin::ArtifactEditor>::fault_notices());
        for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {{
            let shown = semio_framework::fault_notice_text(&table, "{tag}.mesh.range", fault.params.as_deref(), semio_ui_locale::Terminology::Native, locale).unwrap_or_else(|| panic!("the range refusal has a {{locale:?}} notice"));
            assert!(!shown.contains('{{') && shown.contains(field) && shown.contains(value) && shown.contains(range), "{{locale:?}}: {{shown}}");
        }}
'''
    open(f,'w',encoding='utf-8').write(s.replace(old,new))
