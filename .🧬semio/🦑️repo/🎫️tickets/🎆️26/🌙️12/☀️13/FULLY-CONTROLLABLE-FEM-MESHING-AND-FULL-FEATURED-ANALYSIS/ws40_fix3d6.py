f="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/✍️edit-while-running/🦀️.rs"
s=open(f,encoding='utf-8').read()
i=s.index("fn load(value: &str)")
j=s.index("async fn edit(")
new='''fn load(app: &Fem3dApp, value: &str) -> Fem3dCommand {
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{load_id, FemLoad};
    let snapshot = app.snapshot().expect("snapshot");
    let (case, load) = snapshot.load_cases.iter().find_map(|case| case.loads.iter().find(|load| matches!(load, FemLoad::Nodal { .. })).map(|load| (case, load))).expect("a nodal load");
    Fem3dCommand::PatchLoad(PatchLoad { id: semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_load_target(&case.id, load_id(load)).unwrap(), field: "value".into(), value: value.into() })
}

'''
s=s[:i]+new+s[j:]
s=s.replace('edit(&mut app, &mut drivers, &mut seen, load("-12345"), 1)','let command = load(&app, "-12345");\n    edit(&mut app, &mut drivers, &mut seen, command, 1)')
s=s.replace('dispatch_unsettled(&mut app, load("-54321")).await;','let command = load(&app, "-54321");\n    dispatch_unsettled(&mut app, command).await;')
s=s.replace('let dof = snapshot.load_cases.iter().find(|case| case.id == "dead").and_then(|case| case.loads.first()).map(|load| format!("{load:?}")).unwrap_or_default();','let dof = snapshot.load_cases.iter().flat_map(|case| case.loads.iter()).map(|load| format!("{load:?}")).collect::<String>();')
open(f,'w',encoding='utf-8').write(s)
