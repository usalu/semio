use super::rename_at;
use std::{ffi::CString, fs, io, os::fd::AsRawFd};

#[test]
fn kernel_atomic_publication_matches_the_shared_cases() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("cases.json")).unwrap();
    let scratch = std::env::temp_dir().join(format!("semio-rename-{}", std::process::id()));
    fs::create_dir(&scratch).unwrap();
    let directory = fs::File::open(&scratch).unwrap();
    let names = ["from", "to"].map(|s| CString::new(s).unwrap());
    for row in cases {
        for (index, key) in ["source", "destination"].into_iter().enumerate() {
            let path = scratch.join(names[index].to_str().unwrap());
            if let Some(value) = row[key].as_str() { fs::write(path, value).unwrap(); }
        }
        let flags = if row["operation"] == "exclusive" { 1 } else { 2 };
        let status = rename_at(directory.as_raw_fd(), &names[0], directory.as_raw_fd(), &names[1], flags);
        let expected = match row["error"].as_str() {
            Some("exists") => Some(io::ErrorKind::AlreadyExists),
            Some("missing") => Some(io::ErrorKind::NotFound),
            None => None,
            _ => panic!("unknown expected error"),
        };
        assert_eq!((status != 0).then(|| io::Error::last_os_error().kind()), expected);
        for (i, name) in names.iter().enumerate() {
            let path = scratch.join(name.to_str().unwrap());
            assert_eq!(fs::read_to_string(&path).ok().as_deref(), row["after"][i].as_str());
            if path.exists() { fs::remove_file(path).unwrap(); }
        }
    }
    fs::remove_dir(scratch).unwrap();
}
