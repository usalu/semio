#[test]
fn authored_examples_match_their_twins_and_round_trip_through_sqlite() {
    use pack::snapshot::{ArtifactDsl, ArtifactPack};
    use std::{fs, path::PathBuf};
    let assets=PathBuf::from(env!("NORM_ASSETS"));
    let mut files=Vec::new();
    let mut folders=vec![assets];
    while let Some(dir)=folders.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path=entry.unwrap().path();
            if path.is_dir() { folders.push(path); } else { files.push(path); }
        }
    }
    files.sort();
    let id=|path:&std::path::Path| path.parent().unwrap().file_name().unwrap().to_string_lossy().trim_start_matches(|c:char| !c.is_ascii_alphanumeric()).to_owned();
    let mut errors=Vec::new();
    let mut tested=0;
    for dsl in files.iter().filter(|path|path.to_string_lossy().ends_with(".dsl.semio")) {
        let name=id(dsl);
        let snapshot=Snapshot::parse_dsl(&fs::read_to_string(dsl).unwrap()).unwrap_or_else(|error|panic!("{name} DSL: {error:?}"));
        let limits=SqliteDatabaseLimits::default();
        let db=caller::with_sqlite_recipient(limits,&mut |_|true,|c|snapshot.to_sqlite_database(c)).unwrap_or_else(|error|panic!("{name} project: {error:?}"));
        let restored=caller::with_sqlite_recipient(limits,&mut |_|true,|c|Snapshot::from_sqlite_database(&db,c)).unwrap_or_else(|error|panic!("{name} restore: {error:?}"));
        if restored!=snapshot {errors.push(format!("{name} relational reconstruction differs"));}
        for twin in files.iter().filter(|path|id(path)==name) {
            let path=twin.to_string_lossy();
            if path.ends_with(".pack.semio") {
                let bytes=fs::read(twin).unwrap();
                let canonical = snapshot.encode_pack();
                if Snapshot::decode_pack(&canonical).ok().as_ref() != Some(&snapshot) {
                    errors.push(format!("{name} canonical pack does not decode to its DSL"));
                } else if canonical != bytes {
                    if std::env::var("NORM_REPAIR_EXAMPLE_PACK").ok().as_deref() == Some(path.as_ref()) {
                        assert_eq!(fs::read(twin).unwrap(), bytes, "example pack changed before repair");
                        fs::write(twin, canonical).unwrap();
                        println!("replaced stale pack {path}");
                    } else {
                        errors.push(format!("{name} pack differs {path}"));
                    }
                }
            } else if path.ends_with(".json") {
                let decoded=semio_framework_pack_json::from_json_str::<Snapshot>(&fs::read_to_string(twin).unwrap(),semio_framework_pack_json::JsonMemberPolicy::Reject);
                if decoded.ok().as_ref() != Some(&snapshot) {
                    if let Some(output) = std::env::var_os("NORM_EXAMPLE_JSON_DIAGNOSTICS") {
                        let canonical = semio_framework_pack_json::to_json_string(&snapshot);
                        let check = semio_framework_pack_json::from_json_str::<Snapshot>(&canonical, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("canonical JSON decodes");
                        assert!(check == snapshot, "canonical JSON changed the example");
                        fs::write(PathBuf::from(output).join(format!("{name}.json")), canonical).unwrap();
                    }
                    errors.push(format!("{name} JSON differs {path}"));
                }
            }
        }
        tested+=1;
    }
    println!("verified {tested} DSL examples against relational storage and committed twins");
    assert!(tested>0 && errors.is_empty(),"{}",errors.join("\n"));
}
