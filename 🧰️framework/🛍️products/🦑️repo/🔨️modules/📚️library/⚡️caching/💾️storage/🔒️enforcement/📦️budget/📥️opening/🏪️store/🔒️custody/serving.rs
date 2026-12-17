//! 🪞️ Keeps the files of the current sealed generation, and nothing else, in plain directories on the host volume next to the graph image, so readers of the last sealed generation never depend on a mount that maintenance may detach. The seal publishes it as its last step; readers only read it.

use super::{GraphGenerationFiles, GraphReservationError, GraphStoreBackend, GraphStoreRead};
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds};
use std::path::{Component, Path, PathBuf};
use std::time::Instant;

const POINTER: &str = "current";
const POINTER_BYTES: u64 = 65;
const MAXIMUM_BYTES: u64 = 512 << 20;
const MAXIMUM_FILES: usize = 1 << 20;
const KEPT: usize = 2;
const HEAD_BYTES: usize = 4096;

/// 🏷️ Which store answered a generation read: the mounted image, the retained copy while the image is detached, or the retained copy that the mounted head names, read without any lease.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphServed { Mounted, Retained, Serving }

/// 🪞️ The retained copy of the current sealed generation, published whole and atomically; at most the current and the previous copy stay on disk.
pub struct ServingCopy { root: PathBuf }

type Failure = GraphReservationError;

fn failed<T>(_: T) -> Failure { Failure::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::ServingCopyIo) }

fn stamped(stamp: &str) -> bool { stamp.len() == 64 && stamp.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) }

fn relative(path: &str) -> bool { !path.is_empty() && Path::new(path).components().all(|part| matches!(part, Component::Normal(_))) }

fn read_record(workspace: &Workspace, path: &str, maximum: u64, cancelled: &dyn Fn() -> bool) -> Option<String> {
    let mut bytes = Vec::new();
    workspace.observe_owned_file_bytes(path, maximum, None, cancelled, &mut |part| bytes.extend_from_slice(part)).ok()??;
    String::from_utf8(bytes).ok()
}

fn head_names(workspace: &Workspace, name: &str, cancelled: &dyn Fn() -> bool) -> bool {
    read_record(workspace, "generations/current.json", HEAD_BYTES as u64, cancelled)
        .and_then(|text| parse_bounded_buffer(&text, JsonBufferBounds::for_bytes(HEAD_BYTES), cancelled).ok())
        .is_some_and(|head| head["manifest"].as_str() == Some(name))
}

fn mounted_names(mount: &Path, name: &str, cancelled: &dyn Fn() -> bool) -> bool {
    Workspace::new(mount).is_ok_and(|directory| head_names(&directory, name, cancelled))
}

impl ServingCopy {
    /// 📍️ Places the copy beside the mount of the graph image, on the host volume that holds the image file.
    pub fn beside_mount(mount: &Path) -> Self { Self { root: mount.parent().unwrap_or(mount).join("serving") } }

    /// 📍️ Places the copy beside the graph image of one budget root.
    pub fn beside_graph_image(budget_root: &Path) -> Self { Self { root: budget_root.join("g").join("serving") } }

    /// 📍️ Uses an explicit directory.
    pub fn at(root: &Path) -> Self { Self { root: root.into() } }

    /// 📏️ The most bytes one retained generation may take, which the disk warden counts under the writer `graph-serving-copy`.
    pub const fn maximum_bytes() -> u64 { MAXIMUM_BYTES }

    fn current(&self, cancelled: &dyn Fn() -> bool) -> Option<String> {
        let text = read_record(&Workspace::new(&self.root).ok()?, POINTER, POINTER_BYTES, cancelled)?;
        let stamp = text.strip_suffix('\n').unwrap_or(&text);
        stamped(stamp).then(|| stamp.to_owned())
    }

    /// 🚢️ Publishes exactly the given files of the mounted store under the stamp of the generation they belong to, unless that generation is already retained; returns whether it published. Nothing becomes current unless every file was copied within the bound.
    pub fn publish(&self, source: &Path, stamp: &str, files: &[String], cancelled: &dyn Fn() -> bool) -> Result<bool, Failure> {
        if !stamped(stamp) || files.len() > MAXIMUM_FILES || !files.iter().all(|path| relative(path)) { return Err(Failure::Invalid); }
        if self.current(cancelled).as_deref() == Some(stamp) && self.root.join(stamp).is_dir() { return Ok(false); }
        let staging = self.root.join(format!(".{stamp}.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&staging);
        std::fs::create_dir_all(&staging).map_err(failed)?;
        let built = (|| {
            let mut left = MAXIMUM_BYTES;
            for path in files {
                if cancelled() { return Err(Failure::Cancelled); }
                let from = source.join(path);
                let facts = std::fs::symlink_metadata(&from).map_err(|_| Failure::Changed)?;
                if !facts.is_file() { return Err(Failure::Invalid); }
                left = left.checked_sub(facts.len()).ok_or(Failure::Invalid)?;
                let to = staging.join(path);
                std::fs::create_dir_all(to.parent().ok_or(Failure::Invalid)?).map_err(failed)?;
                std::fs::copy(&from, &to).map_err(failed)?;
            }
            Ok(())
        })();
        if let Err(error) = built { let _ = std::fs::remove_dir_all(&staging); return Err(error); }
        let published = self.root.join(stamp);
        let _ = std::fs::remove_dir_all(&published);
        std::fs::rename(&staging, &published).map_err(failed)?;
        let pointer = self.root.join(format!(".{POINTER}.{}", std::process::id()));
        std::fs::write(&pointer, format!("{stamp}\n")).and_then(|_| std::fs::rename(&pointer, self.root.join(POINTER))).map_err(failed)?;
        self.retire(stamp);
        Ok(true)
    }

    fn matching_head(&self, mount: &Path, cancelled: &dyn Fn() -> bool) -> Option<String> {
        self.current(cancelled).filter(|name| {
            std::fs::symlink_metadata(self.root.join(name)).is_ok_and(|facts| facts.is_dir())
                && mounted_names(mount, name, cancelled)
        })
    }

    fn retire(&self, current: &str) {
        let Ok(entries) = std::fs::read_dir(&self.root) else { return; };
        let mut old: Vec<_> = entries.flatten().filter(|entry| entry.file_name().to_str().is_some_and(|name| name != current && stamped(name)))
            .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path()))).collect();
        old.sort();
        for (_, path) in old.iter().take(old.len().saturating_sub(KEPT - 1)) { let _ = std::fs::remove_dir_all(path); }
        for abandoned in entries_with_prefix(&self.root, '.') { let _ = std::fs::remove_dir_all(abandoned); }
    }

    fn with_files<R>(&self, name: &str, mount: Option<&Path>, cancelled: &dyn Fn() -> bool,
        observe: impl FnOnce(&GraphGenerationFiles<'_>, &dyn Fn() -> bool) -> Result<R, Failure>) -> Result<R, Failure> {
        if cancelled() { return Err(Failure::Cancelled); }
        let directory = Workspace::new(self.root.join(name)).map_err(failed)?;
        let current = || self.current(cancelled).as_deref() == Some(name)
            && head_names(&directory, name, cancelled)
            && mount.is_none_or(|mount| mounted_names(mount, name, cancelled));
        let check = || {
            let current = current();
            if cancelled() { Err(Failure::Cancelled) } else if current { Ok(()) } else { Err(Failure::Changed) }
        };
        check()?;
        let device = directory.root_identity().map_err(failed)?.0;
        let files = GraphGenerationFiles::over(directory.clone(), device, MAXIMUM_BYTES, cancelled);
        let value = observe(&files, &|| mount.is_some() && check().is_ok())?;
        check()?;
        Ok(value)
    }
}

fn entries_with_prefix(root: &Path, prefix: char) -> Vec<PathBuf> {
    std::fs::read_dir(root).into_iter().flatten().flatten().filter(|entry| entry.file_name().to_string_lossy().starts_with(prefix) && entry.path().is_dir()).map(|entry| entry.path()).collect()
}

/// 🔏️ Reads the sealed generation with a check for whether it still authorizes a current report.
pub fn read_graph_generations<R>(budget_root: &Path, backend: GraphStoreBackend, deadline: Instant, cancelled: &dyn Fn() -> bool,
    progress: &dyn Fn(&str), observe: impl FnOnce(&GraphGenerationFiles<'_>, &dyn Fn() -> bool) -> Result<R, Failure>) -> Result<(R, GraphServed), Failure> {
    let stopped = || cancelled() || Instant::now() >= deadline;
    if stopped() { return Err(Failure::Cancelled); }
    let copy = ServingCopy::beside_graph_image(budget_root);
    let mount = budget_root.join("g/m");
    if let Some(name) = copy.matching_head(&mount, &stopped) {
        return copy.with_files(&name, Some(&mount), &stopped, observe).map(|value| (value, GraphServed::Serving));
    }
    let pending = std::cell::RefCell::new(Some(observe));
    let mounted = super::read_settled_repository_graph(budget_root, backend, deadline, cancelled, progress, |store: &GraphStoreRead<'_>| {
        store.with_generations(&stopped, |files| (pending.borrow_mut().take().ok_or(Failure::Invalid)?)(files, &|| !stopped() && store.recheck(&stopped).is_ok()))
    });
    match mounted {
        Ok(value) => Ok((value, GraphServed::Mounted)),
        Err(Failure::Unavailable(_)) if pending.borrow().is_some() => {
            let observe = pending.borrow_mut().take().ok_or(Failure::Invalid)?;
            let name = copy.current(&stopped).ok_or_else(|| {
                if stopped() { Failure::Cancelled } else { Failure::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::ServingCopyAbsent) }
            })?;
            copy.with_files(&name, None, &stopped, observe).map(|value| (value, GraphServed::Retained))
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).canonicalize().unwrap();
        let path = parent.join(format!("sv{name}{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn stamp(character: char) -> String { character.to_string().repeat(64) }

    fn document(character: char, value: &str) -> String {
        serde_json::json!({"manifest":stamp(character),"value":value}).to_string()
    }

    fn generation(source: &Path, body: &str) -> Vec<String> {
        for (path, text) in [("generations/current.json", body), ("generations/o/leaf", "leaf"), ("build-input-closures/inventory.json", "inventory"), ("generations/o/stale", "never needed")] {
            std::fs::create_dir_all(source.join(path).parent().unwrap()).unwrap();
            std::fs::write(source.join(path), text).unwrap();
        }
        ["generations/current.json", "generations/o/leaf", "build-input-closures/inventory.json"].map(str::to_owned).to_vec()
    }

    fn head(copy: &ServingCopy) -> Result<String, Failure> {
        let name = copy.current(&|| false).ok_or(Failure::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::ServingCopyAbsent))?;
        copy.with_files(&name, None, &|| false, |files, _| {
            let mut bytes = Vec::new();
            files.visit("current.json", 1024, &mut |chunk| bytes.extend_from_slice(chunk))?;
            Ok(String::from_utf8(bytes).unwrap())
        })
    }

    #[test]
    fn only_the_named_files_are_retained_and_they_stay_readable_without_the_source() {
        let home = scratch("a");
        let (source, copy) = (home.join("mounted"), ServingCopy::at(&home.join("serving")));
        assert_eq!(head(&copy), Err(Failure::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::ServingCopyAbsent)));
        let expected = document('a', "one");
        let files = generation(&source, &expected);
        assert_eq!(copy.publish(&source, &stamp('a'), &files, &|| false), Ok(true));
        assert_eq!(copy.publish(&source, &stamp('a'), &files, &|| false), Ok(false));
        std::fs::remove_dir_all(&source).unwrap();
        assert_eq!(head(&copy).as_deref(), Ok(expected.as_str()));
        let kept = home.join("serving").join(stamp('a'));
        assert!(kept.join("generations/o/leaf").is_file() && kept.join("build-input-closures/inventory.json").is_file());
        assert!(!kept.join("generations/o/stale").exists());
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_new_generation_replaces_the_copy_atomically_and_only_the_current_and_previous_stay() {
        let home = scratch("b");
        let (source, copy) = (home.join("mounted"), ServingCopy::at(&home.join("serving")));
        for (character, round) in [('a', "one"), ('b', "two"), ('c', "three"), ('d', "four")] {
            let expected = document(character, round);
            let files = generation(&source, &expected);
            assert_eq!(copy.publish(&source, &stamp(character), &files, &|| false), Ok(true), "{round}");
            assert_eq!(head(&copy).as_deref(), Ok(expected.as_str()));
        }
        let mut copies: Vec<_> = std::fs::read_dir(home.join("serving")).unwrap().flatten().filter(|entry| entry.path().is_dir()).map(|entry| entry.file_name().into_string().unwrap()).collect();
        copies.sort();
        assert_eq!(copies, [stamp('c'), stamp('d')]);
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_cancelled_missing_oversized_or_escaping_publication_never_becomes_current() {
        let home = scratch("c");
        let (source, copy) = (home.join("mounted"), ServingCopy::at(&home.join("serving")));
        let files = generation(&source, "one");
        assert_eq!(copy.publish(&source, &stamp('a'), &files, &|| true), Err(Failure::Cancelled));
        assert_eq!(copy.publish(&source, &stamp('a'), &["generations/missing".to_owned()], &|| false), Err(Failure::Changed));
        assert_eq!(copy.publish(&source, &stamp('a'), &["../outside".to_owned()], &|| false), Err(Failure::Invalid));
        assert_eq!(copy.publish(&source, &stamp('a'), &["/etc/hosts".to_owned()], &|| false), Err(Failure::Invalid));
        assert_eq!(copy.publish(&source, "not a stamp", &files, &|| false), Err(Failure::Invalid));
        std::fs::OpenOptions::new().write(true).open(source.join("generations/o/leaf")).unwrap().set_len(MAXIMUM_BYTES + 1).unwrap();
        assert_eq!(copy.publish(&source, &stamp('a'), &files, &|| false), Err(Failure::Invalid));
        assert_eq!(head(&copy), Err(Failure::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::ServingCopyAbsent)));
        assert_eq!(std::fs::read_dir(home.join("serving")).unwrap().flatten().filter(|entry| entry.path().is_dir()).count(), 0);
        std::fs::remove_dir_all(home).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_place_of_a_file_is_refused_instead_of_copied() {
        let home = scratch("d");
        let (source, copy) = (home.join("mounted"), ServingCopy::at(&home.join("serving")));
        let files = generation(&source, "one");
        std::fs::remove_file(source.join("generations/o/leaf")).unwrap();
        std::os::unix::fs::symlink("/etc/hosts", source.join("generations/o/leaf")).unwrap();
        assert_eq!(copy.publish(&source, &stamp('a'), &files, &|| false), Err(Failure::Invalid));
        assert_eq!(head(&copy), Err(Failure::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::ServingCopyAbsent)));
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn the_copy_serves_exactly_the_generation_the_mounted_head_names() {
        let home = scratch("e");
        let (source, copy) = (home.join("mounted"), ServingCopy::at(&home.join("serving")));
        let files = generation(&source, "one");
        assert!(copy.matching_head(&source, &|| false).is_none());
        assert_eq!(copy.publish(&source, &stamp('a'), &files, &|| false), Ok(true));
        assert!(copy.matching_head(&source, &|| false).is_none());
        let named = |manifest: &str| std::fs::write(source.join("generations/current.json"), format!("{{\"generation\":1,\"manifest\":\"{manifest}\"}}")).unwrap();
        named(&stamp('a'));
        assert_eq!(copy.matching_head(&source, &|| false).as_deref(), Some(stamp('a').as_str()));
        named(&stamp('b'));
        assert!(copy.matching_head(&source, &|| false).is_none());
        std::fs::write(source.join("generations/current.json"), "not json").unwrap();
        assert!(copy.matching_head(&source, &|| false).is_none());
        std::fs::remove_dir_all(source.join("generations")).unwrap();
        assert!(copy.matching_head(&source, &|| false).is_none());
        std::fs::create_dir_all(source.join("generations")).unwrap();
        named(&stamp('a'));
        std::fs::remove_dir_all(copy.root.join(stamp('a'))).unwrap();
        assert!(copy.matching_head(&source, &|| false).is_none());
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_retained_read_uses_the_physical_heads_that_admitted_it() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("serving-read.json")).unwrap();
        let home = scratch("pointer");
        for (index, row) in cases.as_array().unwrap().iter().enumerate() {
            let budget = home.join(index.to_string());
            let mount = budget.join("g/m");
            let copy = ServingCopy::beside_graph_image(&budget);
            let mounted_head = mount.join("generations/current.json");
            let json = |letter| format!("{{\"manifest\":\"{}\"}}", stamp(letter));
            let files = generation(&mount, &json('a'));
            copy.publish(&mount, &stamp('a'), &files, &|| false).unwrap();
            let change = row["change"].as_str().unwrap();
            if change == "oversized-copy" {
                std::fs::write(copy.root.join(POINTER), format!("{}{}", stamp('a'), "\n".repeat(8192))).unwrap();
            }
            if change == "wrong-copy-head" {
                std::fs::write(copy.root.join(stamp('a')).join("generations/current.json"), json('b')).unwrap();
            }
            if change == "oversized-mounted" {
                std::fs::write(&mounted_head, format!("{}{}", json('a'), " ".repeat(8192))).unwrap();
            }
            let result = read_graph_generations(&budget, GraphStoreBackend::Directory,
                Instant::now() + std::time::Duration::from_secs(5), &|| change == "cancel", &|_| (), |files, held| {
                    assert_eq!(held(), change != "oversized-mounted");
                    if change == "mounted-during" { std::fs::write(&mounted_head, json('b')).unwrap(); }
                    if change == "copy-during" { std::fs::write(copy.root.join(POINTER), stamp('b')).unwrap(); }
                    assert_eq!(held(), change == "none");
                    let mut bytes = Vec::new();
                    files.visit("o/leaf", 16, &mut |chunk| bytes.extend_from_slice(chunk))?;
                    Ok(String::from_utf8(bytes).unwrap())
                });
            let actual = match result {
                Ok((text, GraphServed::Serving)) => serde_json::json!(["serving",text]),
                Ok((text, GraphServed::Retained)) => serde_json::json!(["retained",text]),
                Err(Failure::Changed) => serde_json::json!(["changed",null]),
                Err(Failure::Cancelled) => serde_json::json!(["cancelled",null]),
                Err(Failure::Unavailable(_)) => serde_json::json!(["unavailable",null]),
                other => panic!("unexpected graph route: {other:?}"),
            };
            assert_eq!(actual, serde_json::json!([row["route"],row["answer"]]), "{}", row["name"]);
        }
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_read_over_a_proved_copy_takes_no_store_hold() {
        let home = scratch("f");
        let budget = home.join("b");
        let (mount, copy) = (budget.join("g").join("m"), ServingCopy::beside_graph_image(&budget));
        let files = generation(&mount, "head");
        std::fs::write(mount.join("generations/current.json"), format!("{{\"manifest\":\"{}\"}}", stamp('a'))).unwrap();
        assert_eq!(copy.publish(&mount, &stamp('a'), &files, &|| false), Ok(true));
        let served = read_graph_generations(&budget, GraphStoreBackend::Directory, Instant::now() + std::time::Duration::from_secs(5), &|| false, &|_| (), |files, held| {
            assert!(held());
            let mut bytes = Vec::new();
            files.visit("o/leaf", 1024, &mut |chunk| bytes.extend_from_slice(chunk))?;
            Ok(String::from_utf8(bytes).unwrap())
        });
        assert_eq!(served, Ok(("leaf".to_owned(), GraphServed::Serving)));
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    #[ignore = "reads the live graph store of the checkout this test runs in"]
    fn the_live_store_read_names_its_failing_check() {
        let mut root = std::env::current_dir().unwrap();
        while !root.join(".cache/b/g/image.json").is_file() { assert!(root.pop(), "no checkout with a graph image above the working directory"); }
        let seen = std::cell::RefCell::new(Vec::new());
        let outcome = read_graph_generations(&root.join(".cache/b"), GraphStoreBackend::Directory, Instant::now() + std::time::Duration::from_secs(60), &|| false, &|step| seen.borrow_mut().push(step.to_owned()), |files, _| {
            let mut bytes = 0;
            files.visit("current.json", 4096, &mut |chunk| bytes += chunk.len())?;
            Ok(bytes)
        });
        eprintln!("steps: {:?}\noutcome: {outcome:?}", seen.borrow());
        assert!(outcome.is_ok(), "{outcome:?}");
    }

    #[test]
    fn the_retained_bytes_are_bounded_by_one_published_constant() {
        assert_eq!(ServingCopy::maximum_bytes(), 512 << 20);
    }
}
