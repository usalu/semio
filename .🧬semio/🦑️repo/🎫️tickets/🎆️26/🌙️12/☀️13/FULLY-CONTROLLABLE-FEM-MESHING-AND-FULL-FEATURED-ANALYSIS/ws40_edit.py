for tag, d in (("fem2d","◻️2d"),("fem3d","🧊️3d")):
    f=f"C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/{d}/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🧮️set-analysis-settings/🦀️.rs"
    s=open(f,encoding='utf-8').read()
    old="""    if let Some(field) = named {
        apply_field(&mut settings, field, payload.value.as_deref().unwrap_or_default())?;
    }"""
    new=f"""    if let Some(field) = named {{
        let value = payload.value.as_deref().unwrap_or_default();
        if let Some(range) = value.trim().parse::<f64>().ok().and_then(|number| semio_s_fem_app_surface::mesh_panel_spec::solver_range_violation(field, number)) {{
            return Err(refuse("{tag}.analysis.range", format!("'{{value}}' is outside {{range}} for '{{field}}'"), &[("field", field), ("value", value), ("range", range.as_str())]));
        }}
        apply_field(&mut settings, field, value)?;
    }}"""
    assert s.count(old)==1,(f,s.count(old))
    open(f,'w',encoding='utf-8').write(s.replace(old,new))
