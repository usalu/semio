# 🪟️ Lets the MCP server answer reading build tools inside its own process. Run after apply.py from the repository root: python3 -I <this file> --apply (without it, it only checks)
import pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
M = pathlib.Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
writes, problems = {}, []

def edit(path, old, new, count=1):
    text = writes.get(path) or path.read_text()
    found = text.count(old)
    if found != count:
        problems.append(f"{path}: expected {count} of {old[:90]!r}, found {found}")
        return
    writes[path] = text.replace(old, new)

claim = M / "📚️library/🏗️build/🏷️claims/⌨️command/🦀️.rs"
text = claim.read_text()
start = text.index("/// 🚦️ Dispatches a supported claim")
if text[text.index("pub fn try_run", start):] != (HERE / "staged/claim-try-run.before.rs").read_text():
    problems.append(f"{claim}: the claim entry changed since it was read")
writes[claim] = text[:start] + (HERE / "staged/claim-try-run.rs").read_text()

queries = M / "📚️library/🏗️build/🗂️queries/🦀️.rs"
edit(queries, "/// 📤️ Prints the selected neutral catalogue query before starting the build backend.\n", """/// 🪟️ The output of a catalogue query without a process, none when the command line needs the build backend.
pub fn answer(args: &[String], env: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    render(args, env, super::version::system_languages)
}

/// 📤️ Prints the selected neutral catalogue query before starting the build backend.
""")

process = M / "🔌️mcp/🏃️process/🦀️.rs"
edit(process, "impl Process<'_> {\n", """impl Process<'_> {
    /// 🌱️ The value a started executable would see for one variable.
    pub fn variable(&self, environment: &BTreeMap<String, String>, name: &str) -> Option<String> {
        if matches!(name, "SEMIO_WORKSPACE_ROOT" | "REPO_ROOT") { return Some(self.root.display().to_string()); }
        environment.get(name).or_else(|| self.policy.set.get(name)).cloned()
            .or_else(|| (!self.policy.strip.iter().any(|key| key == name)).then(|| std::env::var(name).ok()).flatten())
    }

    /// 🪟️ The outcome of an answer given inside this process, bounded like a captured stream.
    pub fn answered(&self, code: i32, text: &str) -> Outcome {
        let mut outcome = Outcome { code, ..Default::default() };
        outcome.stdout.append(text.as_bytes(), self.policy.limits.capture_bytes, self.policy.limits.stdout_bytes);
        outcome
    }

""")

runner = M / "🔌️mcp/🔨️build-runner/🦀️.rs"
edit(runner, "static NEXT_ACTIVITY:", """/// 🪟️ Answers a reading command inside the server process: exit code and standard output, none when only the executable can.
pub type BuildAnswer = std::sync::Arc<dyn Fn(&[String], &Path, &dyn Fn(&str) -> Option<String>, &dyn Fn() -> bool) -> Option<(i32, String)> + Send + Sync>;

static NEXT_ACTIVITY:""")
edit(runner, "    observer: Option<BuildObserver>,\n    binary: PathBuf,\n", "    observer: Option<BuildObserver>,\n    answer: Option<BuildAnswer>,\n    binary: PathBuf,\n")
edit(runner, "        let result = process.run(&plan.argv, &plan.environment, context, None, |message| {\n", """        let answered = self.answer.as_ref().filter(|_| tool.kind == "query").and_then(|answer| {
            answer(&plan.argv, &root, &|name| process.variable(&plan.environment, name), &|| context.is_cancelled())
        });
        let result = if let Some((code, text)) = answered { Ok(process.answered(code, &text)) } else { process.run(&plan.argv, &plan.environment, context, None, |message| {
""")
edit(runner, "                }\n            }\n        });\n        let stopped = context.is_cancelled();\n", "                }\n            }\n        }) };\n        let stopped = context.is_cancelled();\n")
edit(runner, "register_build_tools_root(server, binary, None, move |_| Ok(root.clone()), None)", "register_build_tools_root(server, binary, None, move |_| Ok(root.clone()), None, None)")
edit(runner, "observer: Option<BuildObserver>) -> Result<(), Error> {\n    let runtime = Runtime { observer, ", "observer: Option<BuildObserver>, answer: Option<BuildAnswer>) -> Result<(), Error> {\n    let runtime = Runtime { observer, answer, ")

edit(M / "🔌️mcp/🦀️.rs", "pub use build_runner::{register_build_tools, BuildActivity, ", "pub use build_runner::{register_build_tools, BuildActivity, BuildAnswer, ")
entry = M / "🔌️mcp/🚀️entrypoint/🦀️.rs"
edit(entry, "root: PathBuf, native: Option<PathBuf>, observer: Option<BuildObserver>) -> Result<Server, Error> {", "root: PathBuf, native: Option<PathBuf>, observer: Option<BuildObserver>, answer: Option<BuildAnswer>) -> Result<Server, Error> {")
edit(entry, "move |_| Ok(root.clone()), observer)?;", "move |_| Ok(root.clone()), observer, answer)?;")
edit(entry, "root: PathBuf, native: Option<PathBuf>, observer: Option<BuildObserver>) -> Result<(), Error> {\n    let server = workspace_server(repository, profile, root, native, observer)?;", "root: PathBuf, native: Option<PathBuf>, observer: Option<BuildObserver>, answer: Option<BuildAnswer>) -> Result<(), Error> {\n    let server = workspace_server(repository, profile, root, native, observer, answer)?;")
edit(entry, "    observer: Option<BuildObserver>,\n) -> Result<(), Error>\n", "    observer: Option<BuildObserver>,\n    answer: Option<BuildAnswer>,\n) -> Result<(), Error>\n")
edit(entry, "move |context| build_roots.root(context), observer)?;", "move |context| build_roots.root(context), observer, answer)?;")

mcp = M / "⌨️cli/🧭️repo-cli/🚪️entrypoint/🔌️mcp/🦀️.rs"
edit(mcp, "semio_framework_repo_mcp::workspace_server(repository, profile, root, None, None)", "semio_framework_repo_mcp::workspace_server(repository, profile, root, None, None, None)")
edit(mcp, "    let native = semio_framework_repo_installation::installed_entry();\n", """    let native = semio_framework_repo_installation::installed_entry();
    let answer: semio_framework_repo_mcp::BuildAnswer = std::sync::Arc::new(|argv: &[String], root: &std::path::Path, env: &dyn Fn(&str) -> Option<String>, cancelled: &dyn Fn() -> bool| {
        super::super::claim::answer(argv, root, &|name| env(name), cancelled).or_else(|| super::super::build_queries::answer(argv, env).map(|text| (0, text)))
    });
""")
edit(mcp, ", native, observer),", ", native, observer, Some(answer)),", 2)

if problems:
    raise SystemExit("\n".join(problems))
if "--apply" in sys.argv:
    for path, value in writes.items():
        path.write_text(value)
print(len(writes), "files", "written" if "--apply" in sys.argv else "checked")
