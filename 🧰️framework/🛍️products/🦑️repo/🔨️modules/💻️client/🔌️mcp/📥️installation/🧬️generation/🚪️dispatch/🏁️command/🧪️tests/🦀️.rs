//! 🧪️ Exercises installed dispatch against a private activation and two injected launch ports.

use super::*;
use crate::{layout_policy, name, release_filename, sha256_hex, tests::{release_receipt, root, Source}, InstallSource};
use crate::dispatch::{parts, write_dispatch};
use serde_json::{json, Value};
use std::fs;

fn entry_at(base: &Path) -> (PathBuf, PathBuf) {
    let platform = Platform::host();
    if platform == Platform::Windows {
        let root = base.join(parts("windowsDirectory"));
        let directory = root.join(layout_policy()["windowsPublicDirectory"].as_str().unwrap());
        (root, directory.join(platform.filename()))
    } else {
        (base.join(parts("unixReceiptDirectory")), base.join(parts("unixDirectory")).join(platform.filename()))
    }
}

fn install_at(base: &Path) -> (Store, PathBuf, PathBuf) {
    let (root, entry) = entry_at(base);
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(entry.parent().unwrap()).unwrap();
    let source = Source::new(base, "initial", "release frontend");
    fs::copy(&source.path, &entry).unwrap();
    let receipt = release_receipt(&source, "a");
    fs::write(source.path.with_file_name(release_filename()), &receipt).unwrap();
    let receipt_digest = sha256_hex(&receipt);
    let store = Store::open(&root, Platform::host()).unwrap();
    let published = store.publish(InstallSource {
        frontend: &source.path, frontend_digest: &source.frontend, release_digest: Some(&receipt_digest), mode: "release",
    }, |_| Ok(())).unwrap();
    write_dispatch(&store, "nativeDispatch", &published.id, &published.frontend_digest).unwrap();
    (store, entry, published.frontend)
}

#[test]
fn boot_observation_keeps_raw_dispatch_and_canonical_retirement_paths() {
    let scratch = root("bo");
    let (_, entry, frontend) = install_at(&scratch.path);
    let cases: Value = serde_json::from_str(include_str!("boot-observation.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let supplied = match row["path"].as_str().unwrap() {
            "public-entry" => entry.clone(),
            "generation" => frontend.clone(),
            #[cfg(unix)]
            alias @ ("public-alias" | "generation-alias") => {
                let supplied = scratch.path.join(alias).join(Platform::host().filename());
                fs::create_dir(supplied.parent().unwrap()).unwrap();
                std::os::unix::fs::symlink(if alias == "public-alias" { &entry } else { &frontend }, &supplied).unwrap();
                supplied
            }
            #[cfg(not(unix))]
            "public-alias" | "generation-alias" => continue,
            other => panic!("Unknown executable observation: {other}"),
        };
        let held = crate::hold_running_generation(&supplied).unwrap();
        assert_eq!(held.is_some(), row["holdsGeneration"].as_bool().unwrap(), "{row}");
        let dispatched = crate::dispatch_installed(&supplied).unwrap();
        assert_eq!(dispatched.is_some(), row["dispatches"].as_bool().unwrap(), "{row}");
        if let Some(dispatched) = dispatched {
            assert_eq!(dispatched, frontend);
        }
    }
}

#[test]
fn installed_dispatch_matches_raw_arguments_profiles_and_exit_fixture() {
    let scratch = root("dp");
    let (_, entry, frontend) = install_at(&scratch.path);
    let cases: Value = serde_json::from_str(include_str!("../../../../🧫️fixtures/dispatcher.json")).unwrap();
    let selection = InstalledDispatch::for_executable(entry).unwrap().unwrap();
    for row in cases.as_array().unwrap() {
        let arguments: Vec<OsString> = row["arguments"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().into()).collect();
        let invocation = InstalledInvocation {
            arguments: &arguments, profile: row["profile"].as_str(), front_active: row["frontActive"].as_bool().unwrap(),
        };
        let result = selection.run(invocation, |forwarded, resolver| {
            assert_eq!(forwarded.arguments, arguments);
            assert_eq!(forwarded.profile, invocation.profile);
            assert_eq!(forwarded.front_active, invocation.front_active);
            assert_eq!(resolver.frontend, frontend);
            Ok(row["frontExit"].as_i64().map(|status| status as i32))
        }, |command| {
            assert_eq!(row["expected"]["route"], "child");
            assert_eq!(command.get_program(), frontend.as_os_str());
            assert!(command.get_args().eq(arguments.iter().map(OsString::as_os_str)));
            row["childExit"].as_i64().map(|status| status as i32)
                .ok_or_else(|| io::ErrorKind::Interrupted.into())
        });
        if row["expected"]["error"] == "interrupted" {
            assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted);
        } else {
            assert_eq!(result.unwrap(), row["expected"]["status"].as_i64().unwrap() as i32, "{}", row["name"]);
        }
    }
}

#[test]
fn installed_dispatch_rechecks_activation_for_mcp_restarts() {
    let scratch = root("dr");
    let (store, entry, first) = install_at(&scratch.path);
    let selection = InstalledDispatch::for_executable(entry).unwrap().unwrap();
    let replacement = Source::new(&scratch.path, "replacement", "next frontend");
    let receipt = release_receipt(&replacement, "b");
    fs::write(replacement.path.with_file_name(release_filename()), &receipt).unwrap();
    let digest = sha256_hex(&receipt);
    let next = store.publish(InstallSource {
        frontend: &replacement.path, frontend_digest: &replacement.frontend, release_digest: Some(&digest), mode: "release",
    }, |_| Ok(())).unwrap();
    assert_eq!(selection.frontend(), first);
    assert_eq!(selection.resolve_frontend().unwrap(), next.frontend);
    assert!(InstalledDispatch::for_executable(first).unwrap().is_none());
    fs::write(store.root.join(name("nativeDispatch")), json!({"version":1,"generation":next.id,"digest":"bad"}).to_string()).unwrap();
    assert_eq!(selection.resolve_frontend().unwrap_err().kind(), io::ErrorKind::InvalidData);
}

#[cfg(any(unix, windows))]
#[test]
fn installed_dispatch_preserves_nonunicode_arguments() {
    #[cfg(unix)]
    let raw = {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(b"raw-\xff".to_vec())
    };
    #[cfg(windows)]
    let raw = {
        use std::os::windows::ffi::OsStringExt;
        OsString::from_wide(&[b'x' as u16, 0xd800])
    };
    let scratch = root("du");
    let (_, entry, _) = install_at(&scratch.path);
    let selection = InstalledDispatch::for_executable(entry).unwrap().unwrap();
    let args = [raw.clone()];
    let invocation = InstalledInvocation { arguments: &args, profile: None, front_active: false };
    let status = selection.run(invocation, |forwarded, _| {
        assert_eq!(forwarded.arguments, args);
        Ok(None)
    }, |command| {
        assert_eq!(command.get_args().next(), Some(raw.as_os_str()));
        Ok(0)
    }).unwrap();
    assert_eq!(status, 0);
}
