use super::*;

#[test]
fn creation_binds_the_original_descriptor() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("publication.json")).unwrap();
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let home = fs::canonicalize(scratch).unwrap().join(format!("pub-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    for row in rows.as_array().unwrap() {
        let path = home.join("ticket");
        let file = File::create_new(&path).unwrap();
        if row["original"] == false {
            fs::rename(&path, home.join("moved")).unwrap();
            fs::write(&path, b"other").unwrap();
        }
        let bound = PublishedFile::from_created(&path, &file);
        assert_eq!(bound.is_ok(), row["accepted"].as_bool().unwrap());
        drop(file);
        fs::remove_file(path).unwrap();
    }
    fs::remove_dir_all(home).unwrap();
}
