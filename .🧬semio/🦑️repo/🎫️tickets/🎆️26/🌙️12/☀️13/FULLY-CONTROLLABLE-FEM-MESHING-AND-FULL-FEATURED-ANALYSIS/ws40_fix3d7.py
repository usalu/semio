f="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/✍️edit-while-running/🦀️.rs"
s=open(f,encoding='utf-8').read()
i=s.index("fn load(app: &Fem3dApp")
j=s.index("async fn edit(")
new='''fn load(app: &Fem3dApp, value: &str) -> Fem3dCommand {
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{load_id, FemLoad};
    let snapshot = app.snapshot().expect("snapshot");
    let (case, load, field) = snapshot.load_cases.iter().find_map(|case| case.loads.iter().find_map(|load| match load { FemLoad::Nodal { .. } => Some((case, load, "value")), FemLoad::Area { .. } => Some((case, load, "pressure")), _ => None })).unwrap_or_else(|| panic!("a nodal or area load in {:?}", snapshot.load_cases));
    Fem3dCommand::PatchLoad(PatchLoad { id: semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_load_target(&case.id, load_id(load)).unwrap(), field: field.into(), value: value.into() })
}

'''
s=s[:i]+new+s[j:]
open(f,'w',encoding='utf-8').write(s)
