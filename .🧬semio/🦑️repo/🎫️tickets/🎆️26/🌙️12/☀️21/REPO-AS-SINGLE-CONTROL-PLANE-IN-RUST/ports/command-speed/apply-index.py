"""📇️ File and folder listings, search and query on the tree index: new files and exact hunks, each applied once, nothing written when one does not fit or the tree index still lacks what they call. Anchored on the tree after turns 5 to 18. Usage: python3 apply-index.py [--check]"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = HERE
while not os.path.exists(os.path.join(ROOT, "CLAUDE.md")):
    ROOT = os.path.dirname(ROOT)
MODULES = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
CODEBASE = MODULES + "🗂️codebase/"
WALK = CODEBASE + "🚶️walk/🦀️.rs"
INVENTORY = CODEBASE + "🚶️walk/📋️inventory/🦀️.rs"
FS = MODULES + "🔗️graphql/🗄️fs-context/"
CONTEXT = FS + "🔌️repo-context-port/🦀️.rs"
CORE = FS + "🏠️context-core/🦀️.rs"
CLI = MODULES + "⌨️cli/🧭️repo-cli/"
FRAMEWORK = CLI + "🎮️command-framework/🦀️.rs"
PROJECTION = CLI + "🚀️run-and-projection/🦀️.rs"
ARTIFACTS = CLI + "🚦️verbs/📁️artifact-verbs/🦀️.rs"
QUERIES = CLI + "🚦️verbs/🔎️query-verbs/🦀️.rs"
ENTRY = MODULES + "⌨️cli/🚪️entrypoint/🦀️.rs"
TREE_INDEX = MODULES + "📇️tree-index/🦀️.rs"
NEEDED = ("fn ignores_in", "pub link: bool", "fn with_patience")
NEW = (
    (CODEBASE + "🚶️walk/📋️inventory/📇️indexed/🦀️.rs", "indexed.rs"),
    (CODEBASE + "🧪️tests/📇️indexed-listing/🦀️.rs", "parity.rs"),
    (CODEBASE + "🧪️tests/📇️indexed-listing/🔣️.json", "parity.json"),
    (CODEBASE + "🚶️walk/📋️inventory/📇️indexed/⏱️current/🦀️.rs", "current.rs"),
    (CODEBASE + "🧪️tests/⏱️current-rows/🦀️.rs", "current-tests.rs"),
)
HUNKS = []


def hunk(path, old, new, count=1):
    HUNKS.append((path, old, new, count))


hunk(CODEBASE + "📦️packages/🦀️rust/Cargo.toml", """semio-framework-repo-model = { path = "../../../📐️model/📦️packages/🦀️rust" }
""", """semio-framework-repo-model = { path = "../../../📐️model/📦️packages/🦀️rust" }
semio-framework-repo-tree-index = { path = "../../../📇️tree-index/📦️packages/🦀️rust" }
""")
hunk("Cargo.lock", '''name = "semio-framework-repo-codebase"
version = "0.1.0"
dependencies = [
 "semio-framework-repo-identity",
 "semio-framework-repo-languages",
 "semio-framework-repo-model",
''', '''name = "semio-framework-repo-codebase"
version = "0.1.0"
dependencies = [
 "semio-framework-repo-identity",
 "semio-framework-repo-languages",
 "semio-framework-repo-model",
 "semio-framework-repo-tree-index",
''')

hunk(INVENTORY, """#[path = "parallel.rs"]
mod parallel;
""", """#[path = "parallel.rs"]
mod parallel;

#[path = "📇️indexed/🦀️.rs"]
mod indexed;
pub use indexed::{Current, Found, Route};
pub use indexed::{IndexError, Listed, Mode};
""")
hunk(WALK, """const SOURCE_EXTENSIONS: &[&str]""", """pub use inventory::{Current, Found, Route};
pub use inventory::{IndexError, Listed, Mode};

const SOURCE_EXTENSIONS: &[&str]""")
hunk(CODEBASE + "🦀️.rs", """mod walk;
""", """mod walk;
pub use walk::{Current, Found, Route};
pub use walk::{IndexError, Listed, Mode};
""")

hunk(CORE, "use super::*;\nuse semio_framework_repo_tickets::NullIssueTracker;", "use super::*;\nuse semio_framework_repo_codebase::{Current, Found, IndexError, Route};\nuse semio_framework_repo_tickets::NullIssueTracker;")
hunk(CORE, """    cancelled: Option<Box<dyn Fn() -> bool + Send + Sync>>,
""", """    cancelled: Option<Box<dyn Fn() -> bool + Send + Sync>>,
    progress: Option<Box<dyn Fn(Option<&str>) + Send + Sync>>,
    refresh: Option<fn(&std::path::Path)>,
""")
hunk(CORE, "codebase: Codebase::new(root), cancelled: None", "codebase: Codebase::new(root), cancelled: None, progress: None, refresh: None")
hunk(CORE, """    pub(super) fn may_read(&self) -> bool {""", """    /// 📈️ Hears every folder the tree index visits for the current rows, then `None` once they are answered.
    pub fn with_progress(mut self, progress: impl Fn(Option<&str>) + Send + Sync + 'static) -> Self {
        self.progress = Some(Box::new(progress));
        self
    }

    /// 🔄️ Takes how a detached process brings the index up to date after the walk had to answer.
    pub fn with_refresh(mut self, refresh: fn(&std::path::Path)) -> Self {
        self.refresh = Some(refresh);
        self
    }

    /// 📇️ The current rows of the checkout, never slower than the walk, observed and cancellable; see [`Codebase::visit_current`].
    pub fn visit_current(&self, files: bool, folders: bool, ordered: bool, interim: bool, visit: &mut dyn FnMut(Found<'_>) -> bool) -> Result<Current, IndexError> {
        let say = |folder: Option<&str>| if let Some(progress) = &self.progress { progress(folder) };
        let current = self.codebase.visit_current(files, folders, ordered, interim, &|| self.may_read(), &|folder| { say(Some(folder)); true }, visit);
        say(None);
        if let Ok(current) = &current {
            if let Some(refresh) = self.refresh.filter(|_| current.route == Route::Walk && self.codebase.claim_refresh()) { refresh(&self.root); }
            if !current.unchecked.is_empty() {
                let (count, named) = (current.unchecked.len(), current.unchecked.iter().take(5).cloned().collect::<Vec<_>>().join(", "));
                eprintln!("{count} unreadable, not listed completely: {named}\\n{count} unlesbar, nicht vollständig aufgeführt: {named}");
            }
        }
        current
    }

    pub(super) fn with_current(&self, files: bool, folders: bool, ordered: bool, mut visit: impl FnMut(&str, bool)) {
        let answered = self.visit_current(files, folders, ordered, false, &mut |found| {
            if let Found::Row(path, folder) = found { visit(path, folder); }
            true
        });
        if let Err(error @ IndexError::Unreadable(_)) = answered { eprintln!("{error}"); }
    }

    pub(super) fn may_read(&self) -> bool {""")

hunk(CONTEXT, """        self.codebase.visit_scope_folders_after("", "", &mut || true, &mut |path| { result.push(self.listed_folder(path)); true });
""", """        self.with_current(false, true, true, |path, _| result.push(self.listed_folder(path)));
""")
hunk(CONTEXT, """        self.codebase.visit_scope_files_after("", "", &mut || true, &mut |path| { result.push(self.listed_file(path)); true });
""", """        self.with_current(true, false, true, |path, _| result.push(self.listed_file(path)));
""")
hunk(CONTEXT, """            self.codebase.visit_whole_tree_paths(include_files, &mut check, &mut visit);
""", """            self.with_current(include_files, true, false, |path, folder| if folder { folders.push(self.listed_folder(path)) } else { files.push(self.listed_file(path)) });
""")

hunk(FRAMEWORK, """        match self.control() {
            Some(control) => context.with_cancellation(move || (control.cancelled)()),
            None => context,
        }
    }
""", """        let Some(control) = self.control() else { return context };
        let language = control.language;
        let context = context.with_cancellation(move || (control.cancelled)()).with_refresh(spawn_refresh);
        if self.is_tty { context.with_progress(indexing(language)) } else { context }
    }
""")
hunk(FRAMEWORK, """//#endregion 🎮️CommandFramework""", """/// 🔁️ The private argument of the detached process that refreshes the tree index; the checkout root follows it.
pub const REFRESH_INDEX_ARGUMENT: &str = "--refresh-codebase-index-v1";

/// 🔄️ What the detached process does.
pub fn refresh_index(root: &std::path::Path) {
    let _ = FsRepoContext::open(root).codebase().refresh_index();
}

fn spawn_refresh(root: &std::path::Path) {
    let Ok(program) = std::env::current_exe() else { return };
    let mut command = std::process::Command::new(program);
    command.arg(REFRESH_INDEX_ARGUMENT).arg(root).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0208);
    let _ = command.spawn();
}

/// 📈️ The progress line, on the error stream, of a listing that takes longer than half a second; an unknown language reads both.
fn indexing(language: &'static str) -> impl Fn(Option<&str>) + Send + Sync {
    let state = std::sync::Mutex::new((std::time::Instant::now() + std::time::Duration::from_millis(500), 0usize, false));
    move |folder| {
        let Ok(mut state) = state.lock() else { return };
        let Some(folder) = folder else {
            if std::mem::take(&mut state.2) { eprint!("\\r\\x1b[K"); }
            return;
        };
        state.1 += 1;
        let now = std::time::Instant::now();
        if now < state.0 { return; }
        (state.0, state.2) = (now + std::time::Duration::from_millis(200), true);
        let (english, german) = (format!("Indexing {} folders", state.1), format!("Indiziere {} Ordner", state.1));
        let text = match language { "en" => english, "de" => german, _ => format!("{english} / {german}") };
        eprint!("\\r\\x1b[K{text}: {folder}");
    }
}

//#endregion 🎮️CommandFramework""")

hunk(PROJECTION, """!matches!(config.format, Format::Json);
    let control = """, """!matches!(config.format, Format::Json);
    let listing = process && (parsed.chain.len() == 2 && matches!(selected.name(), "search" | "query") || parsed.chain.len() == 3 && matches!(parsed.chain[1].name(), "file" | "folder") && selected.name() == "list");
    let control = """)
hunk(PROJECTION, "blocker_table || process && parsed.chain.len() == 2", "listing || blocker_table || process && parsed.chain.len() == 2")
hunk(PROJECTION, """        let language = match super::help::domain_language(parsed.explicit_language()) {
            Ok(language) => language,
""", """        let language = match super::help::domain_language(parsed.explicit_language()) {
            Ok(language) => language,
            Err(_) if listing => "",
""")

hunk("Cargo.lock", ''' "semio-framework-repo-graphql",
 "semio-framework-repo-hooks",
''', ''' "semio-framework-repo-graphql",
 "semio-framework-repo-graphql-fs",
 "semio-framework-repo-hooks",
''')

hunk(ENTRY, """fn dispatch_private_worker(original: &[OsString]) {
""", """fn dispatch_private_worker(original: &[OsString]) {
    if original.len() == 2 && original[0] == semio_framework_repo_cli_command_framework::REFRESH_INDEX_ARGUMENT {
        semio_framework_repo_cli_command_framework::refresh_index(std::path::Path::new(&original[1]));
        finish(semio_framework_repo_outcome::Outcome::Done.exit());
    }
""")

hunk(ARTIFACTS, """use semio_framework_repo_cli_command_framework::{CliError, Invocation};
""", """use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use semio_framework_repo_cli_event_stream::{go_json, Event, Format};
use semio_framework_repo_codebase::{Found, IndexError};
use semio_framework_repo_graphql_fs::FsRepoContext;
use semio_framework_repo_outcome::Outcome;
use std::collections::BTreeSet;
""")
hunk(ARTIFACTS, """    invocation.graphql("query Folders { repo { folders { id path name kind } } }", json!({}))
}""", """    list_paths(invocation, true)
}""")
hunk(ARTIFACTS, """    invocation.graphql("query Files { repo { files { id path name kind extension } } }", json!({}))
}""", """    list_paths(invocation, false)
}

fn listed_row(context: &FsRepoContext, path: &str, folders: bool) -> serde_json::Value {
    if folders {
        let folder = context.listed_folder(path);
        json!({ "id": folder.id, "path": folder.path, "name": folder.name, "kind": folder.kind.as_str() })
    } else {
        let file = context.listed_file(path);
        json!({ "id": file.id, "path": file.path, "name": file.name, "kind": file.kind, "extension": file.extension })
    }
}

/// 📇️ Writes one row per considered file or folder as soon as it is known, in the component order of the walk. Machine output holds only current rows; a terminal may first read the last listing, named as such with its age, then `+` and `-` lines that correct it.
fn list_paths(invocation: &mut Invocation<'_>, folders: bool) -> Result<(), CliError> {
    let started = std::time::Instant::now();
    let context = invocation.context();
    let language = invocation.control().map_or("", |control| control.language);
    let say = |english: String, german: String| match language { "en" => english, "de" => german, _ => format!("{english} / {german}") };
    let key = if folders { "folders" } else { "files" };
    let json = invocation.config.format == Format::Json;
    let interim = invocation.is_tty && !json;
    if json { invocation.print(&format!("{{\\"repo\\":{{\\"{key}\\":[")); }
    let (mut separator, mut old, mut added) = ("", None::<BTreeSet<String>>, 0usize);
    let answered = context.visit_current(!folders, folders, true, interim, &mut |found| {
        let path = match found {
            Found::Stale(age) => {
                let minutes = age.as_secs() / 60;
                invocation.println(&say(format!("Last listing, {minutes} min old and not current; checking"), format!("Letzte Auflistung, {minutes} min alt und nicht aktuell; wird geprüft")));
                old = Some(BTreeSet::new());
                return true;
            }
            Found::Old(path, _) => {
                if let Some(old) = &mut old { old.insert(path.to_owned()); }
                path
            }
            Found::Row(path, _) => match &mut old {
                Some(old) => {
                    if !old.remove(path) {
                        invocation.println(&format!("+ {path}"));
                        added += 1;
                    }
                    return true;
                }
                None => path,
            },
        };
        let row = listed_row(&context, path, folders);
        if json {
            invocation.print(&format!("{separator}{}", go_json(&row)));
            separator = ",";
            return true;
        }
        invocation.render(&[Event::result("graphql", json!({ "repo": { key: [row] } }))], started).is_ok()
    });
    answered.map_err(|error| if error == IndexError::Cancelled { CliError::Exit(Outcome::Cancelled.exit()) } else { CliError::Message(error.to_string()) })?;
    if json {
        invocation.print("]}}\\n");
        return Ok(());
    }
    if let Some(old) = old {
        for path in &old { invocation.println(&format!("- {path}")); }
        invocation.println(&say(format!("Checked: {added} added, {} removed", old.len()), format!("Geprüft: {added} neu, {} entfernt", old.len())));
    }
    invocation.render(&[Event::finish(Outcome::Done.exit(), "ok")], started)
}""")
hunk(CLI + "🚦️verbs/📦️packages/🦀️rust/Cargo.toml", """semio-framework-repo-outcome = { path = "../../../../🚥️outcome/📦️packages/🦀️rust" }
""", """semio-framework-repo-outcome = { path = "../../../../🚥️outcome/📦️packages/🦀️rust" }
semio-framework-repo-graphql-fs = { path = "../../../../../🔗️graphql/🗄️fs-context/📦️packages/🦀️rust" }
""")

hunk(QUERIES, """use semio_framework_repo_cli_event_stream::{go_json, Format};""", """use semio_framework_repo_cli_event_stream::{go_json, Format};
use semio_framework_repo_outcome::Outcome;""")
hunk(QUERIES, """pub fn search(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let (node, _) = searched_tree(invocation, 0);
""", """fn uncancelled(invocation: &Invocation<'_>) -> Result<(), CliError> {
    if invocation.control().is_some_and(|control| (control.cancelled)()) { return Err(CliError::Exit(Outcome::Cancelled.exit())); }
    Ok(())
}

pub fn search(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let (node, _) = searched_tree(invocation, 0);
    uncancelled(invocation)?;
""")
hunk(QUERIES, """    let matched = semio_framework_repo_tree::search_tree_in_memory(node, &invocation.args().join(" "));
""", """    uncancelled(invocation)?;
    let matched = semio_framework_repo_tree::search_tree_in_memory(node, &invocation.args().join(" "));
""")


def read(path):
    with open(path, encoding="utf-8", newline="") as handle:
        return handle.read()


def main():
    check = "--check" in sys.argv[1:]
    texts, problems = {}, []
    for path, old, new, count in HUNKS:
        if path not in texts:
            texts[path] = read(os.path.join(ROOT, path))
        if new in texts[path]:
            continue
        if texts[path].count(old) != count:
            problems.append(f"{path}: expected {count} of {old[:80]!r}, found {texts[path].count(old)}")
            continue
        texts[path] = texts[path].replace(old, new)
    for path, name in NEW:
        texts[path] = read(os.path.join(HERE, "index-files", name))
        target = os.path.join(ROOT, path)
        if os.path.exists(target) and read(target) != texts[path]:
            problems.append(f"{path}: exists with other content")
        if len(target) > 256:
            problems.append(f"{path}: {len(target)} characters, over 256")
    index = read(os.path.join(ROOT, TREE_INDEX))
    missing = [needed for needed in NEEDED if needed not in index]
    for problem in problems:
        print(problem)
    print(f"hunks and new files: {'do not fit' if problems else 'fit'}")
    if missing:
        print(f"{TREE_INDEX}: waiting for the owner's patch, missing {', '.join(missing)}")
    if problems or missing:
        sys.exit(1)
    for path, text in texts.items():
        target = os.path.join(ROOT, path)
        if os.path.exists(target) and read(target) == text:
            continue
        print(("would change " if check else "changed ") + path)
        if not check:
            os.makedirs(os.path.dirname(target), exist_ok=True)
            with open(target, "w", encoding="utf-8", newline="") as handle:
                handle.write(text)


main()
