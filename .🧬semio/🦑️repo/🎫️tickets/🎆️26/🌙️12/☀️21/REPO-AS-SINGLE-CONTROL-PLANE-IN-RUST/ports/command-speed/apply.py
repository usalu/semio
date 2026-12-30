"""🏎️ Turn-7 wiring of the command-speed changes: exact hunks, each applied once, nothing written when one no longer fits. Usage: python3 apply.py [--check]"""
import os, sys

ROOT = os.path.dirname(os.path.abspath(__file__))
while not os.path.exists(os.path.join(ROOT, "CLAUDE.md")):
    ROOT = os.path.dirname(ROOT)
MODULES = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
MESH = MODULES + "🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/"
ENSURE = MESH + "🛰️ensure/🦀️.rs"
ENTRY = MODULES + "⌨️cli/🚪️entrypoint/🦀️.rs"
WALK = MODULES + "🗂️codebase/🚶️walk/🦀️.rs"
PORT = MODULES + "🔗️graphql/🎥️context-port/🦀️.rs"
CONTEXT = MODULES + "🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs"
EXECUTION = MODULES + "🔗️graphql/⚡️execution/🦀️.rs"
BUILD = MODULES + "📚️library/🏗️build/"
HUNKS = []


def hunk(path, old, new, count=1):
    HUNKS.append((path, old, new, count))


hunk(ENSURE, "//! 🛰️ Checks account mesh readiness using the rules shared with `🟨️.mjs` and starts detached enrolment from the newest hash-verified source snapshot when due. The native entrypoint runs this after workspace consent for routes that reach mesh startup. An interval stamp bounds retries, and notices go to the adjacent log.",
     "//! 🛰️ Checks account mesh readiness using the rules shared with `🟨️.mjs` and starts detached enrolment from the newest hash-verified source snapshot when due. A command reads only this machine ([`ensure_beside`]) and leaves the look at the fleet store to a detached `repo` process ([`ensure`]), so no answer waits for a network drive. An interval stamp bounds looks and retries, and notices go to the adjacent log.")
hunk(ENSURE, """static ROOT: LazyLock<Value>""", """/// 🔁️ The private argument of the detached process that looks at the fleet store; the checkout root follows it.
pub const REFRESH_ARGUMENT: &str = "--refresh-mesh-v1";

static ROOT: LazyLock<Value>""")
hunk(ENSURE, """/// 🛰️ The whole step for the checkout `root`:""", """/// ⏱️ Whether the machine's own state warrants a look at the mesh: none within the interval, or a mesh last seen ready that stopped answering.
pub fn due(listening: bool, stamp: Option<&Value>, now: i64, policy: &Value) -> bool {
    let age = stamp.and_then(|row| row["atMs"].as_i64()).map(|at| now - at);
    let recent = age.is_some_and(|age| age >= 0 && age < policy["ensure"]["intervalMilliseconds"].as_i64().unwrap_or(0));
    !recent || !listening && stamp.is_some_and(|row| row["ready"] == json!(true))
}

fn listening(policy: &Value) -> Option<bool> {
    let rule = &policy["ensure"];
    let address = SocketAddr::new(rule["loopback"].as_str()?.parse().ok()?, policy["port"].as_u64()? as u16);
    Some(TcpStream::connect_timeout(&address, Duration::from_millis(rule["connectMilliseconds"].as_u64()?)).is_ok())
}

fn fleet_directory(policy: &Value) -> Option<(PathBuf, PathBuf)> {
    let home = PathBuf::from(std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?);
    let directory = std::env::var_os("SEMIO_FLEET_MESH_DIR").map(PathBuf::from).unwrap_or_else(|| join(&home, &policy["directory"][platform()].as_str().unwrap_or("").split(['/', '\\\\']).map(String::from).collect::<Vec<_>>()));
    Some((home, directory))
}

/// 🚪️ The part of the step a command waits for: files of this machine and its loopback, never the fleet store. Calls `look` when a look is due and none is running.
pub fn beside(root: &Path, fleet: &Path, look: impl FnOnce(&Path)) {
    let policy = policy();
    let rule = &policy["ensure"];
    if !join(root, &text_list(&rule["machineFile"])).is_file() { return; }
    let (Some(stamp_name), Some(lock_name)) = (rule["stampFile"].as_str(), rule["lockFile"].as_str()) else { return };
    let stamp = read_json(&fleet.join(stamp_name));
    let ready = stamp.as_ref().is_some_and(|row| row["ready"] == json!(true));
    let answering = !ready || listening(policy).unwrap_or(false);
    if !due(answering, stamp.as_ref(), now_ms(), policy) { return; }
    let held = std::path::absolute(fleet.join(lock_name)).ok().and_then(|path| PhysicalLock::open(&path).ok())
        .is_some_and(|lock| lock.try_take(PhysicalLockMode::Exclusive).is_ok_and(|taken| !taken));
    if !held { look(root); }
}

/// 🌱️ What a command runs: [`beside`] with a detached `repo` process as the look.
pub fn ensure_beside(root: &Path) {
    let Some(fleet) = fleet_directory(policy()).and_then(|(_, directory)| directory.parent().map(Path::to_path_buf)) else { return };
    beside(root, &fleet, |root| {
        let Ok(program) = std::env::current_exe() else { return };
        let mut command = Command::new(program);
        command.arg(REFRESH_ARGUMENT).arg(root).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0208);
        let _ = command.spawn();
    });
}

/// 🛰️ The whole step for the checkout `root`:""")
hunk(ENSURE, """    let home = PathBuf::from(std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?);
    let directory = std::env::var_os("SEMIO_FLEET_MESH_DIR").map(PathBuf::from).unwrap_or_else(|| join(&home, &policy["directory"][platform()].as_str().unwrap_or("").split(['/', '\\\\']).map(String::from).collect::<Vec<_>>()));
    let (fleet, now)""", """    let (home, directory) = fleet_directory(policy)?;
    let (fleet, now)""")
hunk(ENSURE, """    let address = SocketAddr::new(rule["loopback"].as_str()?.parse().ok()?, policy["port"].as_u64()? as u16);
    let listening = TcpStream::connect_timeout(&address, Duration::from_millis(rule["connectMilliseconds"].as_u64()?)).is_ok();
    let installed""", """    let listening = listening(policy)?;
    let installed""")
hunk(ENSURE, """        let stamp = read_json(&stamp_file).filter(|row| row["atMs"].is_i64());""", """        let stamp = read_json(&stamp_file).filter(|row| row["atMs"].is_i64() && row["ready"] != json!(true));""")
hunk(ENSURE, """    let _ = refresh_stamp(&mut facts);
    if decision(&facts, policy) != "run" { return None; }""", """    let _ = refresh_stamp(&mut facts);
    let verdict = decision(&facts, policy);
    if verdict == "ready" && fs::create_dir_all(&fleet).is_ok() {
        let _ = write_text_atomic(&stamp_file, &json!({"version": 1, "atMs": now, "ready": true}).to_string(), &|| false);
    }
    if verdict != "run" { return None; }""")

hunk(ENTRY, "semio_framework_repo_cli_mesh_ensure::ensure(root)); };", "semio_framework_repo_cli_mesh_ensure::ensure_beside(root)); };")
hunk(ENTRY, """fn dispatch_private_worker(original: &[OsString]) {
""", """fn dispatch_private_worker(original: &[OsString]) {
    if original.len() == 2 && original[0] == semio_framework_repo_cli_mesh_ensure::REFRESH_ARGUMENT {
        let _ = semio_framework_repo_cli_mesh_ensure::ensure(std::path::Path::new(&original[1]));
        std::process::exit(semio_framework_repo_outcome::Outcome::Done.exit());
    }
""")

TESTS = MESH + "🛰️ensure/🧪️tests/🦀️.rs"
TESTS = MESH + "🧪️tests/🦀️.rs" if not os.path.exists(os.path.join(ROOT, TESTS)) else TESTS
hunk(TESTS, """#[test]
fn only_the_stamped_enrolment_is_ever_signalled() {""", """#[test]
fn a_look_is_due_as_the_shared_cases_say() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/⏱️due.json")).unwrap();
    assert_eq!(policy()["ensure"]["intervalMilliseconds"], fixture["intervalMilliseconds"]);
    for case in fixture["cases"].as_array().unwrap() {
        let stamp = (!case["stamp"].is_null()).then_some(&case["stamp"]);
        assert_eq!(due(case["listening"] == true, stamp, case["nowMs"].as_i64().unwrap(), policy()), case["due"] == true, "{}", case["name"]);
    }
}

#[test]
fn a_command_touches_no_store_and_starts_at_most_one_look() {
    let base = std::env::temp_dir().join(format!("semio-ensure-beside-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let (root, fleet) = (base.join("worktree"), base.join("fleet"));
    fs::create_dir_all(root.join(".cache/f")).unwrap();
    fs::create_dir_all(&fleet).unwrap();
    let looks = |fleet: &Path| { let mut count = 0; beside(&root, fleet, |_| count += 1); count };
    assert_eq!(looks(&fleet), 0, "a machine outside the fleet");
    fs::write(root.join(".cache/f/machine.json"), json!({"originId": "g1-test", "storeRoot": base.join("unmounted").display().to_string()}).to_string()).unwrap();
    assert_eq!(looks(&fleet), 1);
    let lock = fs::File::create(fleet.join("ensure.lock")).unwrap();
    lock.try_lock().unwrap();
    assert_eq!(looks(&fleet), 0, "a look in flight");
    lock.unlock().unwrap();
    fs::write(fleet.join("ensure.json"), json!({"version": 1, "atMs": now_ms()}).to_string()).unwrap();
    assert_eq!(looks(&fleet), 0, "a recent attempt");
    assert!(!base.join("unmounted").exists());
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn only_the_stamped_enrolment_is_ever_signalled() {""")

hunk(WALK, """    /// 🔌️ Walks a subtree in Go's lexical""", """    /// 📍️ Whether [`Codebase::visit_scope_files_after`] would visit this one path: reads its parent folders, walks nothing beside it.
    pub fn considers_file(&self, path: &str) -> bool {
        self.root_dir.join(path).symlink_metadata().is_ok_and(|metadata| metadata.is_file()) && self.considers(path, false)
    }

    /// 📍️ Whether [`Codebase::visit_scope_folders_after`] would visit this one folder.
    pub fn considers_folder(&self, path: &str) -> bool {
        !path.is_empty() && self.root_dir.join(path).symlink_metadata().is_ok_and(|metadata| metadata.is_dir()) && self.considers(path, true)
    }

    fn considers(&self, path: &str, folder: bool) -> bool {
        let extensions = SOURCE_EXTENSIONS.iter().map(|value| (*value).to_owned()).collect();
        let walk = inventory::Walk { codebase: self, rules: &Self::inventory_rules(), extensions: &extensions, visibility: inventory::Visibility::Considered, files: !folder, folders: folder, after: Path::new(""), folder_epoch: None };
        let mut found = false;
        walk.tree_scope(path, &mut || true, &mut |visited, directory| {
            found |= directory == folder && visited == path;
            !folder
        });
        found
    }

    /// 🔌️ Walks a subtree in Go's lexical""")
hunk(WALK, """#[path = "📋️inventory/🦀️.rs"]
mod inventory;
""", """#[path = "📋️inventory/🦀️.rs"]
mod inventory;

#[cfg(test)]
#[path = "../🧪️tests/📍️point-lookup/🦀️.rs"]
mod point_lookup;
""")

hunk(PORT, """    /// 📄️ Every file of the repository.
    fn files(&self) -> Vec<File>;""", """    /// 📄️ Every file of the repository.
    fn files(&self) -> Vec<File>;
    /// 📍️ The file of one path; an implementation answers it without listing the others.
    fn file_at(&self, path: &str) -> Option<File> { self.files().into_iter().find(|file| file.path == path) }
    /// 📍️ The folder of one path.
    fn folder_at(&self, path: &str) -> Option<Folder> { self.folders().into_iter().find(|folder| folder.path == path) }
    /// 📍️ The sections of one file.
    fn sections_of(&self, path: &str) -> Vec<Section> { self.sections().into_iter().filter(|section| section.file_path == path).collect() }
    /// 📍️ The definitions of one file.
    fn definitions_of(&self, path: &str) -> Vec<Definition> { self.definitions().into_iter().filter(|definition| definition.file_path == path).collect() }""")

hunk(CONTEXT, """    fn tree_paths(&self, scope: &str, include_files: bool)""", """    fn file_at(&self, path: &str) -> Option<File> {
        self.codebase.considers_file(path).then(|| self.listed_file(path))
    }

    fn folder_at(&self, path: &str) -> Option<Folder> {
        self.codebase.considers_folder(path).then(|| self.listed_folder(path))
    }

    fn sections_of(&self, path: &str) -> Vec<Section> {
        if !self.codebase.considers_file(path) { return Vec::new(); }
        let Some(content) = self.read(path) else { return Vec::new() };
        let mut sections = semio_framework_repo_languages::parse_sections(&content, path);
        super::entity_lookup::identify_sections(&self.codebase.build_file_id(path), path, "", &mut sections);
        sections
    }

    fn definitions_of(&self, path: &str) -> Vec<Definition> {
        if !self.codebase.considers_file(path) { return Vec::new(); }
        let Some(content) = self.read(path) else { return Vec::new() };
        let file_id = self.codebase.build_file_id(path);
        let mut definitions = semio_framework_repo_codebase::file_definitions(&content, path);
        for definition in &mut definitions { definition.id = semio_framework_repo_codebase::definition_id(&file_id, definition); }
        definitions
    }

    fn tree_paths(&self, scope: &str, include_files: bool)""")

hunk(EXECUTION, "self.context.folders().iter().find(|folder| folder.path == normalized).map_or(Json::Null, folder_source)", "self.context.folder_at(&normalized).as_ref().map_or(Json::Null, folder_source)")
hunk(EXECUTION, "self.context.files().iter().find(|file| file.path == normalized).map_or(Json::Null, file_source)", "self.context.file_at(&normalized).as_ref().map_or(Json::Null, file_source)")
hunk(EXECUTION, "Ok(Json::Array(self.context.sections().iter().filter(|section| section.file_path == path).map(section_source).collect()))", "Ok(Json::Array(self.context.sections_of(&path).iter().map(section_source).collect()))")
hunk(EXECUTION, "Ok(Json::Array(self.context.definitions().iter().filter(|definition| definition.file_path == path).map(definition_source).collect()))", "Ok(Json::Array(self.context.definitions_of(&path).iter().map(definition_source).collect()))")
hunk(EXECUTION, "self.context.sections().iter().find(|section| section.file_path == path && section.path == joined)", "self.context.sections_of(&path).iter().find(|section| section.path == joined)")
hunk(EXECUTION, "self.context.definitions().iter().find(|definition| definition.file_path == path && definition.name == name)", "self.context.definitions_of(&path).iter().find(|definition| definition.name == name)")

CATALOG = BUILD + "⚙️operations/🔣️catalog.json"


def catalog(text):
    """📖️ Lets graph and show need no dependencies under semio; the execution default is unchanged until producer parity."""
    for name in ("graph", "show"):
        start = text.index('"name": "%s",\n      "effect": "query"' % name)
        at = text.index('"requires": "dependencies",', start)
        add = '\n      "toolRequirements": { "semio": "none" },'
        if not text[at + len('"requires": "dependencies",'):].startswith(add):
            text = text[: at + len('"requires": "dependencies",')] + add + text[at + len('"requires": "dependencies",'):]
    return text


def main():
    check = "--check" in sys.argv[1:]
    texts, problems = {}, []

    def load(path):
        if path not in texts:
            with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
                texts[path] = handle.read()
        return texts[path]

    for path, old, new, count in HUNKS:
        text = load(path)
        if new in text:
            continue
        if text.count(old) != count:
            problems.append(f"{path}: expected {count} of {old[:80]!r}, found {text.count(old)}")
            continue
        texts[path] = text.replace(old, new)
    for path, change in ((CATALOG, catalog),):
        try:
            texts[path] = change(load(path))
        except ValueError as error:
            problems.append(f"{path}: {error}")
    for problem in problems:
        print(problem)
    if problems:
        sys.exit(1)
    for path, text in texts.items():
        with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
            same = handle.read() == text
        if not same:
            print(("would change " if check else "changed ") + path)
            if not check:
                with open(os.path.join(ROOT, path), "w", encoding="utf-8", newline="") as handle:
                    handle.write(text)


main()
