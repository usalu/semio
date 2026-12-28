//! 🧬️ The TypeScript bindings rendered from the owned schema metadata equal the checked-in generated file.
#[test]
fn exports_typescript_bindings() {
    crate::schema_metadata::validate().unwrap();
    let rendered = crate::schema_metadata::render_typescript();
    if let Some(path) = std::env::var_os("SEMIO_TYPEGEN_OUT") {
        std::fs::write(path, &rendered).unwrap();
    } else {
        assert_eq!(rendered, include_str!("../../../🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts"));
    }
}

#[test]
fn editor_fields_survive_projection() {
    for case in include_str!("editor-fields.tsv").lines() {
        let fields = case.split('\t').collect::<Vec<_>>();
        let [owner, field, presence, ty] = fields.as_slice() else { panic!("invalid editor field") };
        let row = crate::schema_metadata::TYPES.iter().find(|row| row.name == *owner).unwrap();
        let suffix = match *presence { "optional" => "?", "required" => "", _ => panic!("invalid presence") };
        assert!(row.typescript.contains(&format!("{field}{suffix}: {ty},")), "{owner}.{field}");
    }
}
