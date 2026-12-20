//! 🪪️ Resolves the session's public address and private resident credential.

use semio_framework_agent_sessions as store;
use serde_json::json;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

pub(super) struct Identity {
    pub(super) agent: String,
    pub(super) address: String,
    pub(super) token: Option<String>,
}

pub(super) fn resolve(root: &Path, env: store::Environment<'_>) -> Result<Identity, ()> {
    let rules = store::policy();
    let registry = store::registry(env);
    let worktree = store::worktree(root);
    let record = if let Some(address) = env(store::text(&rules["environment"]["session"])).filter(|value| !value.is_empty()) {
        let (tree, id) = store::address_parts(&address).filter(|(tree, _)| *tree == worktree).ok_or(())?;
        store::read(&registry, tree, id).ok_or(())?
    } else {
        let environment = store::client_environment(env);
        let ancestry = if store::has_client_environment(env) { Vec::new() } else { store::system_ancestry(semio_framework_repo_workspace::spawn_command) };
        let (derived, _) = store::derive(&json!({"environment":environment,"ancestry":ancestry})).map_err(|_| ())?;
        let id = store::text(&derived["id"]);
        match store::read(&registry, &worktree, id) {
            Some(record) => record,
            None => match fs::symlink_metadata(registry.join(&worktree).join(format!("{id}.json"))) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => derived,
                _ => return Err(()),
            },
        }
    };
    let id = store::text(&record["id"]);
    let token = match env("SEMIO_SERVICE_TOKEN").filter(|value| !value.is_empty()) {
        Some(explicit) => Some(explicit),
        None => {
            let token = private_token(&registry.join(&worktree).join(format!("{id}.token"))).map_err(|_| ())?;
            if token.is_none() && record["capability"]["expiresAtMs"].is_number() { return Err(()); }
            token
        }
    };
    Ok(Identity { agent: super::agent_id(store::text(&record["agent"]["id"]), "default"), address: format!("{worktree}.{id}"), token })
}

fn private_token(path: &Path) -> io::Result<Option<String>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid private resident credential");
    if !metadata.is_file() { return Err(invalid()); }
    let file = fs::File::open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let opened = file.metadata()?;
        if metadata.ino() != opened.ino() || metadata.dev() != opened.dev() || opened.mode() & 0o077 != 0 { return Err(invalid()); }
    }
    const LIMIT: u64 = 3 + 8192 + 1 + 43;
    let mut token = String::new();
    file.take(LIMIT + 1).read_to_string(&mut token)?;
    if token.is_empty() || token.len() as u64 > LIMIT { return Err(invalid()); }
    Ok(Some(token))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn credentials_and_wire_match_shared_session_vectors() {
        let cases: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🪪️identity.json")).unwrap();
        let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = base.join(format!("resident-credentials-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(root.clone());
        let registry = root.join("registry");
        let worktree = store::worktree(&root);
        let address = format!("{worktree}.a1");
        let directory = registry.join(&worktree);
        store::private_directory(&directory).unwrap();
        let record_path = directory.join("a1.json");
        let token_path = directory.join("a1.token");
        let other_path = directory.join("other");
        store::atomic(&other_path, cases["issued"].as_str().unwrap().as_bytes(), 0o600).unwrap();

        for row in cases["cases"].as_array().unwrap() {
            let name = row["name"].as_str().unwrap();
            let expected = row["expected"].as_str().unwrap();
            let _ = fs::remove_file(&token_path);
            let _ = fs::remove_file(&record_path);
            let mut record = cases["session"].clone();
            record["worktree"] = json!(worktree);
            if row["local"] == true { record["capability"].as_object_mut().unwrap().remove("expiresAtMs"); }
            if row["closed"] != true {
                store::atomic(&record_path, record.to_string().as_bytes(), 0o600).unwrap();
            }

            match row["file"].as_str() {
                Some("issued") => store::atomic(&token_path, cases["issued"].as_str().unwrap().as_bytes(), 0o600).unwrap(),
                Some("public") if cfg!(unix) => store::atomic(&token_path, cases["issued"].as_str().unwrap().as_bytes(), 0o644).unwrap(),
                #[cfg(unix)]
                Some("symlink") => std::os::unix::fs::symlink(&other_path, &token_path).unwrap(),
                #[cfg(windows)]
                Some("symlink") => if std::os::windows::fs::symlink_file(&other_path, &token_path).is_err() { continue; },
                Some("public") => continue,
                _ => {}
            }

            let result = resolve(&root, &|variable| match variable {
                "SEMIO_AGENT_SESSION_DIRECTORY" => Some(registry.to_string_lossy().into_owned()),
                "SEMIO_AGENT_SESSION" => Some(row["address"].as_str().unwrap_or(&address).into()),
                "SEMIO_SERVICE_TOKEN" => row["override"].as_str().and_then(|key| cases[key].as_str()).map(str::to_owned),
                _ => None,
            });
            if expected == "refuse" { assert!(result.is_err(), "{name}"); continue; }
            let identity = result.unwrap_or_else(|_| panic!("missing identity in {name}"));
            let wire = super::super::request_wire(&[0x5a; 32], "fixture", &identity, "run", &["fixture:build"], &["en"], ||
                if expected == "mint" { Ok([1; 8]) } else { panic!("replacement capability minted in {name}") }).unwrap();
            let (hello, request) = wire.split_once('\n').unwrap();
            let hello: Value = serde_json::from_str(hello).unwrap();
            let request: Value = serde_json::from_str(request).unwrap();
            assert_eq!(hello["client"]["lane"], "delegate-1", "{name}");
            assert_eq!(request["env"]["SEMIO_AGENT_SESSION"], address, "{name}");
            assert!(!request["env"].as_object().unwrap().contains_key("SEMIO_SERVICE_TOKEN"), "{name}");
            if expected == "mint" {
                assert!(hello["cap"].as_str().is_some_and(|value| value.starts_with("v1.")), "{name}");
            } else {
                assert!(hello["cap"] == cases[expected], "{name}");
            }
        }
    }
}
