use super::*;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};

const EMPTY: &str = r#"{"version":1,"owners":[],"catalogProviders":[]}"#;

#[test]
fn registry_identity_matches_independent_neutral_vectors() {
    let rows: serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let expected=row["digest"].as_str().map(str::to_owned).ok_or(Invalid);
        assert_eq!(identity(&row["registry"].to_string(),&||false),expected,"{}",row["id"]);
    }
}

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize=AtomicUsize::new(0);
        let parent=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        fs::create_dir_all(&parent).unwrap();
        let directory=fs::canonicalize(parent).unwrap().join(format!("registry-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
        fs::create_dir(&directory).unwrap();
        Self(directory)
    }

    fn registry(&self) -> PathBuf { self.0.join(&LAW.file) }
}

impl Drop for Fixture {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn observes_missing_regular_replaced_and_cancelled_registry() {
    let fixture=Fixture::new();
    let capture=||RegistryAuthority::capture(&fixture.0,&||false);
    assert_eq!(capture().unwrap_err(),Missing);
    fs::write(fixture.registry(),EMPTY).unwrap();
    let original=capture().unwrap();
    let temporary=fixture.0.join("replacement");
    fs::rename(fixture.registry(),&temporary).unwrap();
    fs::write(fixture.registry(),EMPTY).unwrap();
    assert_eq!(original.recheck(&||false),Err(Changed));
    let current=capture().unwrap();
    assert_eq!(current.identity(),original.identity());
    assert_eq!(current.recheck(&||true),Err(Cancelled));
    assert_eq!(RegistryAuthority::capture(&fixture.0,&||true).unwrap_err(),Cancelled);
    fs::write(fixture.registry(),br#"{"version":1,"owners":[],"catalogProviders":[{"ownerRoot":"x","sourcePath":"y","consumerRoots":["z"]}]}"#).unwrap();
    assert_ne!(capture().unwrap().identity(),original.identity());
    assert_eq!(current.recheck(&||false),Err(Changed));
}

#[test]
fn refuses_multiple_hard_links_and_oversized_source() {
    let fixture=Fixture::new();
    fs::write(fixture.registry(),EMPTY).unwrap();
    let alias=fixture.0.join("hardlink");
    fs::hard_link(fixture.registry(),&alias).unwrap();
    assert_eq!(RegistryAuthority::capture(&fixture.0,&||false).unwrap_err(),Unavailable);
    fs::remove_file(alias).unwrap();
    fs::File::options().write(true).open(fixture.registry()).unwrap().set_len(LAW.maximum+1).unwrap();
    assert_eq!(RegistryAuthority::capture(&fixture.0,&||false).unwrap_err(),Unavailable);
}

#[cfg(unix)]
#[test]
fn refuses_aliased_entries_and_ancestors() {
    use std::os::unix::fs::symlink;
    let fixture=Fixture::new();
    let physical=fixture.0.join("physical");
    let linked=fixture.0.join("linked");
    fs::create_dir(&physical).unwrap();
    fs::write(physical.join(&LAW.file),EMPTY).unwrap();
    symlink(&physical,&linked).unwrap();
    symlink(physical.join(&LAW.file),fixture.registry()).unwrap();
    assert!(RegistryAuthority::capture(&linked,&||false).is_err());
    assert!(RegistryAuthority::capture(&fixture.0,&||false).is_err());
    assert!(RegistryAuthority::capture(&physical,&||false).is_ok());
}

#[cfg(unix)]
#[test]
fn rechecks_physical_ancestor_mode_and_identity() {
    use std::os::unix::fs::PermissionsExt;
    let fixture=Fixture::new();
    let parent=fixture.0.join("parent");
    let child=parent.join("workspace");
    fs::create_dir_all(&child).unwrap();
    fs::write(child.join(&LAW.file),EMPTY).unwrap();
    let authority=RegistryAuthority::capture(&child,&||false).unwrap();
    let mode=fs::metadata(&parent).unwrap().permissions().mode();
    fs::set_permissions(&parent,fs::Permissions::from_mode(mode ^ 0o020)).unwrap();
    assert_eq!(authority.recheck(&||false),Err(Changed));
    fs::set_permissions(&parent,fs::Permissions::from_mode(mode)).unwrap();
    assert!(authority.recheck(&||false).is_ok());
    fs::rename(&parent,fixture.0.join("previous")).unwrap();
    fs::create_dir_all(&child).unwrap();
    fs::write(child.join(&LAW.file),EMPTY).unwrap();
    assert_eq!(authority.recheck(&||false),Err(Changed));
}

#[test]
#[ignore = "measures an actual checkout owner registry"]
fn measure_workspace_registry() {
    let root=PathBuf::from(std::env::var_os("SEMIO_WORKSPACE_ROOT").unwrap());
    for _ in 0..10 {
        let started=std::time::Instant::now();
        let authority=RegistryAuthority::capture(&root,&||false).unwrap();
        eprintln!("{} {:.4}",authority.identity(),started.elapsed().as_secs_f64()*1000.);
    }
}

#[test]
#[cfg(unix)]
fn a_settled_unchanged_registry_is_remembered_and_a_changed_one_is_read_again() {
    let fixture=Fixture::new();
    let observations=fixture.0.join("observations");
    let capture=||RegistryAuthority::capture_remembered(&fixture.0,&observations,&||false).unwrap();
    let recalls=||source::memo::RECALLS.with(|count|count.get());
    let settle=||{
        let past=std::time::SystemTime::now()-std::time::Duration::from_secs(60);
        fs::OpenOptions::new().write(true).open(fixture.registry()).unwrap().set_modified(past).unwrap();
    };
    fs::write(fixture.registry(),EMPTY).unwrap();
    settle();
    std::thread::sleep(std::time::Duration::from_millis(2100));
    let first=capture();
    let before=recalls();
    let second=capture();
    assert_eq!((second.identity(),second.source_digest()),(first.identity(),first.source_digest()));
    assert!(recalls()>before);
    assert_eq!(second.identity(),RegistryAuthority::capture(&fixture.0,&||false).unwrap().identity());
    fs::write(fixture.registry(),br#"{"version":1,"owners":[],"catalogProviders":[{"ownerRoot":"x","sourcePath":"y","consumerRoots":["z"]}]}"#).unwrap();
    let third=capture();
    assert_ne!(third.identity(),first.identity());
    assert_ne!(third.source_digest(),first.source_digest());
    fs::write(fixture.registry(),b"not json").unwrap();
    assert_eq!(RegistryAuthority::capture_remembered(&fixture.0,&observations,&||false).unwrap_err(),Invalid);
}
