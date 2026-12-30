# 🔌️ Wires the command declaration into the tree (turn 10). Run from the repository root: python3 -I <this file> --apply (without it, it only checks)
# Every edit names the exact text it replaces and must find it exactly once, so a changed file stops the whole run before anything is written.
import pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
M = pathlib.Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
C = M / "⌨️cli/🧭️repo-cli"
writes, problems = {}, []

def edit(path, old, new, count=1):
    text = writes.get(path) or path.read_text()
    found = text.count(old)
    if found != count:
        problems.append(f"{path}: expected {count} of {old[:90]!r}, found {found}")
        return
    writes[path] = text.replace(old, new)

def dependencies(path, lines, header="[dependencies]\n"):
    edit(path, header, header + lines)

# Workspace and crates.
edit(pathlib.Path("Cargo.toml"), '    "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/📦️packages/🦀️rust",\n',
     '    "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📇️commands/📦️packages/🦀️rust",\n    "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/📦️packages/🦀️rust",\n')
tree_manifest = C / "🌳️command-tree/📦️packages/🦀️rust/Cargo.toml"
edit(tree_manifest, 'semio-framework-repo-blockers = { path = "../../../../../🚧️blockers/📦️packages/🦀️rust" }\n', 'semio-framework-repo-commands = { path = "../../../../📇️commands/📦️packages/🦀️rust" }\n')
edit(tree_manifest, 'serde = { workspace = true }\nserde_json = { workspace = true }\n', '')
mcp_manifest = M / "🔌️mcp/📦️packages/🦀️rust/Cargo.toml"
commands_from_mcp = 'semio-framework-repo-commands = { path = "../../../⌨️cli/📇️commands/📦️packages/🦀️rust" }\n'
dependencies(mcp_manifest, commands_from_mcp)
dependencies(mcp_manifest, commands_from_mcp, "[build-dependencies]\n")
verb_manifest = M / "⌨️cli/🔌️mcp-verb/📦️packages/🦀️rust/Cargo.toml"
dependencies(verb_manifest, 'semio-framework-repo-cli-command-framework = { path = "../../../🧭️repo-cli/🎮️command-framework/📦️packages/🦀️rust" }\nsemio-framework-repo-commands = { path = "../../../📇️commands/📦️packages/🦀️rust" }\nsemio-framework-repo-outcome = { path = "../../../🚥️outcome/📦️packages/🦀️rust" }\n')
edit(M / "⌨️cli/📦️packages/🦀️rust/Cargo.toml", 'semio-framework-repo-cli-command-tree = { path', 'semio-framework-repo-commands = { path = "../../📇️commands/📦️packages/🦀️rust" }\nsemio-framework-repo-cli-command-tree = { path')

# The build surface takes its exposure decisions from the catalogue.
surface = M / "🔌️mcp/🏗️build-surface/🦀️.rs"
edit(surface, '        let catalogue: Catalogue = read("catalogue", &catalogue.replace("{backends}", &ids.join("|")))?;\n        let policy: BuildPolicy = read("build surface policy", policy)?;\n',
     '        let expanded = catalogue.replace("{backends}", &ids.join("|"));\n        let joined = semio_framework_repo_commands::surface_policy(&read("catalogue", &expanded)?, read("build surface policy", policy)?);\n        let policy: BuildPolicy = read("build surface policy", &joined.to_string())?;\n        let catalogue: Catalogue = read("catalogue", &expanded)?;\n')
build = M / "🔌️mcp/📦️packages/🦀️rust/build.rs"
edit(build, '    let policy: serde_json::Value = serde_json::from_str(POLICY).expect("read build surface");\n',
     '    let catalogue: serde_json::Value = serde_json::from_str(CATALOGUE).expect("remote operation declarations");\n    let policy = semio_framework_repo_commands::surface_policy(&catalogue, serde_json::from_str(POLICY).expect("read build surface"));\n')
edit(build, '    let catalogue: serde_json::Value = serde_json::from_str(CATALOGUE).expect("remote operation declarations");\n    let missing', '    let missing')

# The fleet reader takes the value flags from the catalogue.
runtime = C / "🏃️script-runtime/🦀️.rs"
edit(runtime, '        if matches!(key,"--on"|"--language"|"--tool"|"--workers"|"--graph-policy"|"--platform"|"--capability"|"--headroom"|"--memory"|"--seconds"){\n',
     '        if values.iter().any(|flag|flag==key){\n')
edit(runtime, '    let mut words=args[index+1..].iter().map(String::as_str);\n    while let Some(word)=words.next(){\n        if word=="--"{return false;}',
     '    let values=semio_framework_repo_commands::catalogue_value_flags();\n    let mut words=args[index+1..].iter().map(String::as_str);\n    while let Some(word)=words.next(){\n        if word=="--"{return false;}')

# The entry point's read-only check and the runner of the served tools.
entry = M / "⌨️cli/🚪️entrypoint/🦀️.rs"
entry = entry if entry.exists() and "catalogue_queries_are_read_only_tools" in entry.read_text() else C / "🚪️entrypoint/🦀️.rs"
edit(entry, '''     let surface: serde_json::Value = serde_json::from_str(include_str!("../../../🔌️mcp/🖼️assets/🏗️build-surface.json")).unwrap();\n''',
     '''     let catalogue = serde_json::from_str(semio_framework_repo_build_catalogue::JSON).unwrap();\n     let surface = semio_framework_repo_commands::surface_policy(&catalogue, serde_json::from_str(include_str!("../../../🔌️mcp/🖼️assets/🏗️build-surface.json")).unwrap());\n''')
serve = C / "🚪️entrypoint/🔌️mcp/🦀️.rs"
edit(serve, "RepoRepository::open(&root, profile);", "RepoRepository::open(&root, profile).with_runner(crate::run_captured);")
edit(serve, "serve_workspace(RepoRepository::open(&root, profile), profile,", "serve_workspace(RepoRepository::open(&root, profile).with_runner(crate::run_captured), profile,")
edit(serve, "move |root| RepoRepository::open(root, profile),", "move |root| RepoRepository::open(root, profile).with_runner(crate::run_captured),")
edit(C / "🚀️run-and-projection/🦀️.rs", "repository_server(RepoRepository::open(&root, profile), profile,", "repository_server(RepoRepository::open(&root, profile).with_runner(run_captured), profile,")
edit(C / "🦀️.rs", "fn root_command() -> command_tree::Command { command_tree::root(entrypoint::domain_mcp) }\n",
     'fn root_command() -> command_tree::Command { command_tree::root(entrypoint::domain_mcp) }\n\n#[cfg(test)]\n#[path = "🧪️tests/🤖️derived-tools/🦀️.rs"]\nmod derived_tool_tests;\n')

# The served tool list.
repository = M / "🔌️mcp/🗄️repository/🦀️.rs"
edit(repository, "use semio_framework_repo_blockers as blockers;\n", "use semio_framework_repo_blockers as blockers;\nuse semio_framework_repo_commands::{derived_tools, Effect};\n")
edit(repository, '    fn call(&self, context: &Context, name: &str, arguments: &serde_json::Value) -> Result<RepositoryResult, HandlerError>;\n    /// 📚️ Reads one resource URI.\n',
     '    fn call(&self, context: &Context, name: &str, arguments: &serde_json::Value) -> Result<RepositoryResult, HandlerError>;\n    /// 📣️ Runs one tool that may report progress while it works.\n    fn call_observed(&self, context: &Context, name: &str, arguments: &serde_json::Value, _progress: &Progress<\'_>) -> Result<RepositoryResult, HandlerError> {\n        self.call(context, name, arguments)\n    }\n    /// 📚️ Reads one resource URI.\n')
edit(repository, "        if !TOOL_NAMES.contains(&name) {\n", "        if !tool_names().iter().any(|known| known == name) {\n")
edit(repository, "/// 🗒️ Every resource URI, in the order `resources/list` sorts them.\n",
'''/// 🧰️ Every served tool name, hand-written and derived from the command declaration, sorted.
pub fn tool_names() -> Vec<String> {
    let mut names: Vec<String> = TOOL_NAMES.iter().map(|name| (*name).to_string()).chain(derived_tools().into_iter().map(|tool| tool.name)).collect();
    names.sort_unstable();
    names
}

/// 🤖️ The tools the command declaration derives, each described by its command and hinted by its effects.
fn derived_schemas() -> impl Iterator<Item = Tool> {
    derived_tools().into_iter().map(|derived| {
        let required: Vec<&str> = derived.inputs.iter().filter(|input| input.required).map(|input| input.name.as_str()).collect();
        let properties = derived.inputs.iter().map(|input| {
            let schema = match input.kind {
                "boolean" => Schema::boolean(&input.description),
                "integer" => Schema { kind: "integer".to_string(), ..Schema::string(&input.description) },
                "array" => Schema::array(&input.description),
                _ if input.values.is_empty() => Schema { min_length: 1, ..Schema::string(&input.description) },
                _ => choice(&input.description, &input.values.iter().map(String::as_str).collect::<Vec<_>>()),
            };
            (input.name.as_str(), schema)
        }).collect();
        let annotations = ToolAnnotations {
            read_only_hint: Some(derived.effects.iter().all(|effect| matches!(effect, Effect::Reads | Effect::Remote))),
            destructive_hint: Some(derived.effects.contains(&Effect::Deletes)),
            idempotent_hint: None,
            open_world_hint: Some(derived.effects.contains(&Effect::Remote)),
        };
        Tool { name: derived.name.clone(), description: derived.summary.bilingual(), input_schema: Schema::object(properties, &required), output_schema: Some(Tool::result_output_schema()), annotations: Some(annotations), ..Default::default() }
    })
}

/// 🗒️ Every resource URI, in the order `resources/list` sorts them.
''')
edit(repository, '''                &["id", "prompt", "llm", "client"],\n            ),\n        ),\n    ]\n}''', '''                &["id", "prompt", "llm", "client"],\n            ),\n        ),\n    ]\n    .into_iter()\n    .chain(derived_schemas())\n    .collect()\n}''')
edit(repository, "                let result = owned.call(context, &name, &params.arguments)?;\n", "                let result = owned.call_observed(context, &name, &params.arguments, progress)?;\n")

# The production repository runs derived tools in this process.
verb = M / "⌨️cli/🔌️mcp-verb/🦀️.rs"
edit(verb, "use semio_framework_repo_cli_event_stream::format_markdown_result;\n",
     "use semio_framework_repo_cli_command_framework::CommandControl;\nuse semio_framework_repo_cli_event_stream::format_markdown_result;\nuse semio_framework_repo_commands::{derived_tools, DerivedTool};\n")
edit(verb, "use std::collections::BTreeMap;\nuse std::path::{Path, PathBuf};\n", "use std::collections::BTreeMap;\nuse std::io::Write;\nuse std::path::{Path, PathBuf};\nuse std::sync::Arc;\n")
edit(verb, '''pub struct RepoRepository {\n    root: PathBuf,\n    profile: Profile,\n}\n''',
'''pub struct RepoRepository {
    root: PathBuf,
    profile: Profile,
    runner: Option<CommandRunner>,
}

/// 🏃️ Runs one repo command line in this process against a root; output and diagnostics go to the given writers.
pub type CommandRunner = fn(&[String], &Path, CommandControl, &mut dyn Write, &mut dyn Write) -> i32;

/// 📣️ The diagnostics of a running command, each finished line reported as progress.
struct ProgressLines<'a, 'p> {
    context: &'a Context,
    progress: &'a semio_framework_repo_mcp::Progress<'p>,
    text: Vec<u8>,
    reported: usize,
    steps: u32,
}

impl Write for ProgressLines<'_, '_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.text.extend_from_slice(bytes);
        while let Some(length) = self.text[self.reported..].iter().position(|byte| *byte == b'\\n') {
            let line = String::from_utf8_lossy(&self.text[self.reported..self.reported + length]).trim().to_string();
            self.reported += length + 1;
            if !line.is_empty() {
                self.steps += 1;
                let _ = self.progress.report(self.context, f64::from(self.steps) / f64::from(self.steps + 1), None, &line);
            }
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// 🚥️ What a finished command says to an agent: its output, and its outcome under the shared contract.
fn command_result(exit: i32, output: &str, diagnostics: &str) -> RepositoryResult {
    let outcome = semio_framework_repo_outcome::Outcome::of(exit);
    let mut structured = json!({ "ok": exit == 0, "outcome": outcome.key(), "exit": exit, "diagnostics": diagnostics });
    match serde_json::from_str::<Json>(output) {
        Ok(value) => structured["result"] = value,
        Err(_) => structured["output"] = json!(output),
    }
    let text = if output.is_empty() { diagnostics } else { output };
    RepositoryResult { text: text.to_string(), structured: Some(structured.to_string()), is_error: exit != 0 }
}
''')
edit(verb, "        RepoRepository { root: root.to_path_buf(), profile }\n    }\n",
'''        RepoRepository { root: root.to_path_buf(), profile, runner: None }
    }

    /// 🔌️ Gives the repository the in-process command runner its derived tools use.
    pub fn with_runner(mut self, runner: CommandRunner) -> RepoRepository {
        self.runner = Some(runner);
        self
    }

    /// 🤖️ Runs the command a derived tool stands for, passing language, cancellation and progress through.
    fn derived(&self, request: &Context, tool: &DerivedTool, arguments: &Json, progress: &semio_framework_repo_mcp::Progress<'_>) -> Result<RepositoryResult, HandlerError> {
        let runner = self.runner.ok_or_else(|| HandlerError::tool("this server runs no commands"))?;
        let argv = tool.argv(arguments).map_err(|error| HandlerError::tool(&error))?;
        let language = if arguments["language"] == "de" { "de" } else { "en" };
        let cancelled = request.clone();
        let control = CommandControl { cancelled: Arc::new(move || cancelled.is_cancelled()), language };
        let mut output = Vec::new();
        let mut diagnostics = ProgressLines { context: request, progress, text: Vec::new(), reported: 0, steps: 0 };
        let exit = runner(&argv, &self.root, control, &mut output, &mut diagnostics);
        Ok(command_result(exit, &String::from_utf8_lossy(&output), &String::from_utf8_lossy(&diagnostics.text)))
    }
''')
edit(verb, "impl Repository for RepoRepository {\n",
'''impl Repository for RepoRepository {
    fn call_observed(&self, request: &Context, name: &str, arguments: &Json, progress: &semio_framework_repo_mcp::Progress<'_>) -> Result<RepositoryResult, HandlerError> {
        match derived_tools().into_iter().find(|tool| tool.name == name) {
            Some(tool) => self.derived(request, &tool, arguments, progress),
            None => self.call(request, name, arguments),
        }
    }

''')

# Tests that list the served tools.
edit(M / "🔌️mcp/🧪️tests/🔬️unit/🦀️.rs", '("tools/list", "tools", TOOL_NAMES.len())', '("tools/list", "tools", tool_names().len())')
surface_test = M / "⌨️cli/🔌️mcp-verb/🧪️tests/🔃️tool-surface/🦀️.rs"
edit(surface_test, "Limits, Profile, TOOL_NAMES};", "Limits, Profile, tool_names};")
edit(surface_test, '''    assert_eq!(published, handled());\n    assert_eq!(published, TOOL_NAMES.iter().map(|name| name.to_string()).collect());\n''',
     '''    let derived = semio_framework_repo_commands::derived_tools().into_iter().map(|tool| tool.name);\n    assert_eq!(published, handled().into_iter().chain(derived).collect());\n    assert_eq!(published, tool_names().into_iter().collect());\n''')

# Nothing that serves MCP may print on standard output.
for name in ("🔄️management-sync", "🔌️repo-context-port"):
    path = M / f"🔗️graphql/🗄️fs-context/{name}/🦀️.rs"
    text = path.read_text()
    import re
    writes[path] = re.sub(r"(?<![a-z])println!\(", "eprintln!(", text)

# TypeScript readers of the surface policy and of the command tree.
surface_ts = M / "🔌️mcp/🧪️tests/🏗️build-surface/🟦️.ts"
edit(surface_ts, 'import { defineTestAdapter }', 'import { surfacePolicy } from "../../../⌨️cli/📇️commands/🟦️.ts";\nimport { defineTestAdapter }')
edit(surface_ts, 'const policy = read("🔌️mcp", "🖼️assets", "🏗️build-surface.json");\n', 'const policy = surfacePolicy(catalogue, read("🔌️mcp", "🖼️assets", "🏗️build-surface.json"));\n')
contract = M / "🔌️mcp/🧪️tests/🏗️build-surface/flag-contract.test.ts"
edit(contract, 'import {join} from "node:path";\n', 'import {join} from "node:path";\nimport {surfacePolicy} from "../../../⌨️cli/📇️commands/🟦️.ts";\n')
edit(contract, 'policy=read("🔌️mcp","🖼️assets","🏗️build-surface.json");', 'policy=surfacePolicy(catalogue,read("🔌️mcp","🖼️assets","🏗️build-surface.json"));')

# Whole files: the declaration and the tree built from it (both owned by this port).
if (C / "🌳️command-tree/root.json").read_bytes() != (HERE / "staged/root.before.json").read_bytes():
    problems.append("root.json changed since it was read: add the new rows to declare.py and regenerate")
writes[C / "🌳️command-tree/root.json"] = (HERE / "staged/root.json").read_text()
writes[C / "🌳️command-tree/flags.json"] = (HERE / "staged/flags.json").read_text()
writes[C / "🌳️command-tree/🦀️.rs"] = (HERE / "staged/command-tree.rs").read_text()
writes[C / "🌳️command-tree/🧬️schema/root.json"] = (HERE / "staged/tree-schema.json").read_text()
writes[C / "🌳️command-tree/🧪️tests/🟦️.ts"] = (HERE / "staged/tree-test.ts").read_text()
test = C / "🧪️tests/🤖️derived-tools/🦀️.rs"
writes[test] = (HERE / "staged/derived-tools-test.rs").read_text()

# 🧐️ Destructive artifact commands: listed, refused under another agent's claim, confirmed where a folder or many files change.
MOVE = M / "🚚️move"
for source, target in (("review.rs", "🧐️review/🦀️.rs"), ("test.rs", "🧐️review/🧪️tests/🦀️.rs"), ("test.ts", "🧐️review/🧪️tests/🟦️.ts"), ("cases.json", "🧐️review/🧫️fixtures/🔣️.json")):
    writes[MOVE / target] = (HERE / "staged/review" / source).read_text()
edit(MOVE / "🦀️.rs", '#[path = "🧲️extract/🦀️.rs"]\n', '#[path = "🧐️review/🦀️.rs"]\nmod review;\npub use review::{affected, confirmation, listing, needs_confirmation, review, Affected, DiskTree, Tree};\n#[path = "🧲️extract/🦀️.rs"]\n')

claim = M / "📚️library/🏗️build/🏷️claims/⌨️command/🦀️.rs"
edit(claim, "/// 🚦️ Dispatches a supported claim without starting a build runtime.\n", """/// 🚧️ The first of these paths another agent holds, with that agent.
pub fn holder(root: &Path, paths: &[String], env: sessions::Environment<'_>) -> Result<Option<(String, String)>, String> {
    let query = claims::Query { now: sessions::now(), cancelled: &|| false, progress: &|_, _| {} };
    let (_, events, _) = claims::Directories::look(root, env, &query).map_err(|_| "The claims cannot be read / Die Ansprüche sind nicht lesbar".to_owned())?;
    let agent = agent_name(&current_identity(root, env).unwrap_or_default());
    let state = claims::fold(&events, sessions::now());
    Ok(paths.iter().filter_map(|path| claims::normalize(path).ok().flatten()).find_map(|path| {
        let verdict = claims::verdict(&state, &agent, &path);
        (verdict["granted"] != true).then(|| (path.clone(), sessions::text(&verdict["holder"]).to_owned()))
    }))
}

/// 🚦️ Dispatches a supported claim without starting a build runtime.
""")

CONTEXT = M / "🔗️graphql/🗄️fs-context"
edit(CONTEXT / "📦️packages/🦀️rust/Cargo.toml", "semio-framework-repo-codebase = { path", 'semio-framework-repo-claim-command = { path = "../../../../📚️library/🏗️build/🏷️claims/⌨️command/📦️packages/🦀️rust" }\nsemio-framework-repo-codebase = { path')
core = CONTEXT / "🏠️context-core/🦀️.rs"
edit(core, "    cancelled: Option<Box<dyn Fn() -> bool + Send + Sync>>,\n", "    cancelled: Option<Box<dyn Fn() -> bool + Send + Sync>>,\n    confirmation: String,\n    reviewed: std::sync::Mutex<Vec<String>>,\n")
edit(core, "codebase: Codebase::new(root), cancelled: None }", "codebase: Codebase::new(root), cancelled: None, confirmation: String::new(), reviewed: Default::default() }")
edit(core, "    pub(super) fn may_read(&self) -> bool {\n", """    /// 🔏️ Carries the token that confirms the file list of a destructive change.
    pub fn with_confirmation(mut self, confirmation: String) -> Self {
        self.confirmation = confirmation;
        self
    }

    /// 🧾️ The files the destructive changes of this context touched, once.
    pub fn reviewed(&self) -> Vec<String> {
        self.reviewed.lock().map(|mut lines| std::mem::take(&mut *lines)).unwrap_or_default()
    }

    /// 🧐️ Admits a destructive plan and keeps its file list.
    pub(super) fn admit(&self, plan: &semio_framework_repo_move::Plan, bulk: bool, also: &[&str]) -> Result<(), ContextError> {
        let env = |name: &str| std::env::var(name).ok();
        let lines = semio_framework_repo_move::review(plan, &semio_framework_repo_move::DiskTree(&self.root), &self.confirmation, bulk, also, &|paths| {
            semio_framework_repo_claim_command::holder(&self.root, paths, &env)
        })
        .map_err(ContextError::new)?;
        if let Ok(mut reviewed) = self.reviewed.lock() {
            reviewed.extend(lines);
        }
        Ok(())
    }

    pub(super) fn may_read(&self) -> bool {
""")
support = CONTEXT / "🎯️goal-and-file-support/🦀️.rs"
edit(support, "    /// 📄️ The header region a new file opens with", """    /// 🚧️ Applies a plan that removes, moves or rewrites, after its review.
    pub(super) fn apply_reviewed(&self, read: &semio_framework_repo_move::Workspace, plan: Result<semio_framework_repo_move::Plan, semio_framework_repo_move::MoveError>, bulk: bool, also: &[&str]) -> Result<Vec<String>, ContextError> {
        let plan = plan.map_err(|error| ContextError::new(error.0))?;
        self.admit(&plan, bulk, also)?;
        self.apply(read, Ok(plan))
    }

    /// 📄️ The header region a new file opens with""")
port = CONTEXT / "🔌️repo-context-port/🦀️.rs"
for name, args, also in (("folder_move", "source, destination", "source, destination"), ("folder_delete", "path", "path"), ("file_move", "source, destination", "source, destination"), ("file_delete", "path", "path"), ("section_delete", "file, name", "file")):
    edit(port, f"self.apply(&workspace, semio_framework_repo_move::plan_{name}(&workspace, {args}))?;", f"self.apply_reviewed(&workspace, semio_framework_repo_move::plan_{name}(&workspace, {args}), false, &[{also}])?;")
refactor = CONTEXT / "🔧️refactor-operations/🦀️.rs"
edit(refactor, "self.apply(&workspace, semio_framework_repo_move::plan_integrate(&workspace, source, target_section, target_file, target_parent))", "self.apply_reviewed(&workspace, semio_framework_repo_move::plan_integrate(&workspace, source, target_section, target_file, target_parent), false, &[source, target_file])")
edit(refactor, "self.apply(&workspace, semio_framework_repo_move::plan_rename(&workspace, old_token, new_token, scope))", "self.apply_reviewed(&workspace, semio_framework_repo_move::plan_rename(&workspace, old_token, new_token, scope), true, &[])")
edit(refactor, "        for (index, revision) in changes {\n", """        let mut plan = semio_framework_repo_move::Plan::default();
        plan.changes = changes.iter().map(|(index, _)| semio_framework_repo_move::Change::Write { path: fixed_sources[*index].path.clone(), content: fixed_sources[*index].content.clone() }).collect();
        self.admit(&plan, true, &[])?;
        for (index, revision) in changes {
""")

framework = C / "🎮️command-framework/🦀️.rs"
edit(framework, "        let context = FsRepoContext::open(&self.root());\n", '        let context = FsRepoContext::open(&self.root()).with_confirmation(self.text("confirm"));\n')
edit(framework, "        let events = graphql_events(&context, query, &variables);\n        self.render(&events, started)\n", """        let events = graphql_events(&context, query, &variables);
        for line in context.reviewed() {
            let _ = writeln!(self.err, "{line}");
        }
        self.render(&events, started)
""")
artifacts = C / "🚦️verbs/📁️artifact-verbs/🦀️.rs"
edit(artifacts, "    print_lines(invocation, lines);\n    Ok(())\n}\n\npub fn integrate(", "    print_lines(invocation, context.reviewed());\n    print_lines(invocation, lines);\n    Ok(())\n}\n\npub fn integrate(")
edit(artifacts, "            let lines = context.integrate_file(&source.path, &name, &target.path, &parent).map_err(|error| CliError::Message(error.message))?;\n            print_lines(invocation, lines);\n", "            let lines = context.integrate_file(&source.path, &name, &target.path, &parent).map_err(|error| CliError::Message(error.message))?;\n            print_lines(invocation, context.reviewed());\n            print_lines(invocation, lines);\n")
edit(artifacts, "    let lines = context.integrate_file(&file, &target_section, &target_file, &parent).map_err(|error| CliError::Message(error.message))?;\n    print_lines(invocation, lines);\n", "    let lines = context.integrate_file(&file, &target_section, &target_file, &parent).map_err(|error| CliError::Message(error.message))?;\n    print_lines(invocation, context.reviewed());\n    print_lines(invocation, lines);\n")
edit(artifacts, "    let lines = invocation.context().rename_token(&invocation.arg(0), &invocation.arg(1), &invocation.arg(2)).map_err(|error| CliError::Message(error.message))?;\n", "    let context = invocation.context();\n    let lines = context.rename_token(&invocation.arg(0), &invocation.arg(1), &invocation.arg(2)).map_err(|error| CliError::Message(error.message))?;\n    print_lines(invocation, context.reviewed());\n")
statutes = C / "🚦️verbs/⚖️statute-verbs/🦀️.rs"
edit(statutes, "    let fixed = invocation.context().autofix(scope.as_deref()).map_err(|error| CliError::Message(error.message))?;\n", """    let context = invocation.context();
    let fixed = context.autofix(scope.as_deref()).map_err(|error| CliError::Message(error.message))?;
    for line in context.reviewed() {
        let _ = writeln!(invocation.err, "{line}");
    }
""")

# 🏭️ Generating the documents of a technology is its own command.
metrics = C / "🚦️verbs/📊️code-metric-verbs/🦀️.rs"
start = metrics.read_text()
old = start[start.index("pub fn technology(invocation"):start.index("/// 📜️ Every technology the stream options keep.")]
edit(metrics, old, """pub fn technology(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    if invocation.args().is_empty() {
        invocation.show_help()
    } else {
        invocation.invalid_usage()
    }
}

pub fn technology_generate(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let kind = invocation.arg(1);
    if invocation.args().len() == 2 && matches!(kind.as_str(), "todos" | "requirements" | "docs") {
        documents::generate(invocation, &kind)
    } else {
        invocation.invalid_usage()
    }
}

""")
edit(C / "🚦️verbs/🦀️.rs", "technology, technology_list, technology_tree};", "technology, technology_generate, technology_list, technology_tree};")
documents = C / "🚦️verbs/📊️code-metric-verbs/📚️documents/🧪️tests"
edit(documents / "🦀️.rs", '"technology", "Drawing", "generate", kind]', '"technology", "generate", "Drawing", kind]')
edit(documents / "🟦️.ts", '"technology",technology,"generate","todos"]', '"technology","generate",technology,"todos"]')
edit(documents / "🟦️.ts", '"technology","Drawing","generate",kind]', '"technology","generate","Drawing",kind]')

# 🚫️ A runner is no way around an unpublished command.
loader = M / "⌨️cli/📇️commands"
for target, piece in ((loader / "🦀️.rs", "loader.rs"), (loader / "🟦️.ts", "loader.ts")):
    text = writes.get(target) or target.read_text()
    writes[target] = text + (HERE / "staged/runner" / piece).read_text()
tests_ts = loader / "🧪️tests/🟦️.ts"
edit(tests_ts, 'operations} from "../🟦️.ts";', 'operations, refusedInsideRunner} from "../🟦️.ts";')
writes[tests_ts] += (HERE / "staged/runner/test.ts").read_text()
tests_rs = loader / "🧪️tests/🦀️.rs"
writes[tests_rs] = tests_rs.read_text() + (HERE / "staged/runner/test.rs").read_text()
writes[loader / "🧫️fixtures/🔣️runner.json"] = (HERE / "staged/runner/cases.json").read_text()
for fixture in sorted((HERE / "staged/fixtures").glob("*.json")):
    writes[loader / "🧫️fixtures" / fixture.name] = fixture.read_text()
edit(M / "⌨️cli/🚪️entrypoint/🦀️.rs", "    if entrypoint::legacy_cache_lease_v1(&argv) {\n", """    let runner = [&["exec"][..], &["capacity", "run"], &["scheduler", "run"]].into_iter().find(|path| argv.iter().skip_while(|word| word.starts_with("--language")).take(path.len()).eq(path.iter()));
    if let Some((command, reason)) = runner.and_then(|_| semio_framework_repo_commands::refused_inside_runner(&argv, &std::env::current_dir().ok().and_then(|cwd| semio_framework_repo_workspace::select_repo_root(&cwd, root.as_deref()).ok()).map_or_else(String::new, |path| path.display().to_string()))) {
        eprintln!("{}", Voice::of_process(&argv).say(&format!("Refused: `repo {command}` cannot be started through a runner. {}", reason.en), &format!("Abgelehnt: `repo {command}` lässt sich nicht über einen Ausführer starten. {}", reason.de)));
        finish(Outcome::Refused.exit());
    }
    if entrypoint::legacy_cache_lease_v1(&argv) {
""")

# 🪪️ The run record names the calling agent.
record = pathlib.Path("🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🦀️.rs")
edit(record, '        active::track(&directory, u64::from(pid), at).ok()?;\n', """        let derived = || semio_framework_agent_sessions::has_client_environment(env)
            .then(|| semio_framework_agent_sessions::derive(&json!({"environment":semio_framework_agent_sessions::client_environment(env),"ancestry":[]})).ok())
            .flatten()
            .and_then(|(seed, _)| seed["agent"]["id"].as_str().map(str::to_owned));
        if let Some(agent) = env("SEMIO_AGENT").filter(|value| !value.is_empty()).or_else(derived) {
            record["agent"] = json!(agent);
        }
        active::track(&directory, u64::from(pid), at).ok()?;
""")

# 🗺️ A landing names its files before anything runs.
LAND = M / "📚️library/🏗️build/🚉️land"
edit(LAND / "🧭️flow/🟦️.ts", ' id=changeset.stage.id;\n paths=landCadencePathsV1(', ' id=changeset.stage.id;\n if(request.mode!=="rollback")for(const entry of changeset.entries)notice(text("changeset.entry",{op:entry.op,path:entry.path}));\n paths=landCadencePathsV1(')
edit(LAND / "📖️texts/🔣️.json", '    "changeset.empty": {\n', '    "changeset.entry": {\n      "en": "changeset: {op} {path}",\n      "de": "Änderungssatz: {op} {path}"\n    },\n    "changeset.empty": {\n')

# 🛬️ Merging live changes stays with a person at the command line, who sees the files first.
edit(LAND / "🧭️flow/🟦️.ts", " if(problems.length&&rebase&&directory!==undefined){\n", ' if(problems.length&&rebase&&directory!==undefined){\n  for(const problem of problems)if(!held.has(problem.path))notice(landTextV1(language,"rebase.candidate",{path:problem.path}));\n')
edit(LAND / "📖️texts/🔣️.json", '    "changeset.empty": {\n', '    "rebase.candidate": {\n      "en": "{path} changed since staging and is about to be merged",\n      "de": "{path} wurde seit dem Vorbereiten geändert und wird jetzt zusammengeführt"\n    },\n    "changeset.empty": {\n')
BUILD = M / "🔌️mcp"
edit(BUILD / "🏗️build-surface/📜️policy/🦀️.rs", '    #[serde(rename = "allowEmpty", default)]\n    pub allow_empty: bool,\n', '    #[serde(rename = "allowEmpty", default)]\n    pub allow_empty: bool,\n    #[serde(default, skip_serializing_if = "Vec::is_empty")]\n    pub refuse: Vec<String>,\n')
edit(BUILD / "🏗️build-surface/🦀️.rs", "    pub argv: bool,\n    pub(crate) remote_list: String,\n", "    pub argv: bool,\n    pub refuse: Vec<String>,\n    pub(crate) remote_list: String,\n")
edit(BUILD / "🏗️build-surface/🦀️.rs", "suffix: row.suffix.clone(), argv: row.argv, ..Default::default() }", "suffix: row.suffix.clone(), argv: row.argv, refuse: row.refuse.clone(), ..Default::default() }")
edit(BUILD / "🧷️invocation/🦀️.rs", "                    if input.argv {\n                        trailing.push(\"--\".into());\n", """                    if let Some(flag) = input.refuse.iter().find(|flag| words.iter().any(|word| word == *flag || word.strip_prefix(flag.as_str()).is_some_and(|rest| rest.starts_with('=')))) {
                        return Err(Fault::new("tool-word-refused").with("name", name).with("flag", flag).say(Voice::Both, |_| Some(REFUSED_WORD)));
                    }
                    if input.argv {
                        trailing.push("--".into());
""")
edit(BUILD / "🧷️invocation/🦀️.rs", "fn fleet_path(path: &str) -> bool {\n", """/// 🚫️ The refusal of a word that only a person may pass on.
const REFUSED_WORD: Phrase<'static> = Phrase { outcome: Outcome::Refused, en: "{name} must not hold {flag}: a person runs it on the command line", de: "{name} darf {flag} nicht enthalten: eine Person führt das auf der Befehlszeile aus" };

fn fleet_path(path: &str) -> bool {
""")
text = writes.get(BUILD / "🧷️invocation/🦀️.rs") or (BUILD / "🧷️invocation/🦀️.rs").read_text()
line = next(line for line in text.split("\n") if line.startswith("use "))
writes[BUILD / "🧷️invocation/🦀️.rs"] = text.replace(line, "use semio_framework_repo_outcome::{Fault, Outcome, Phrase, Voice};\n" + line, 1)
edit(BUILD / "📦️packages/🦀️rust/Cargo.toml", 'semio-framework-repo-mcp-wire = { path = "../../🪢️wire/📦️packages/🦀️rust" }\n', 'semio-framework-repo-mcp-wire = { path = "../../🪢️wire/📦️packages/🦀️rust" }\nsemio-framework-repo-outcome = { path = "../../../⌨️cli/🚥️outcome/📦️packages/🦀️rust" }\n')
lock = pathlib.Path("Cargo.lock")
text = writes.get(lock) or lock.read_text()
head = 'name = "semio-framework-repo-mcp"\nversion = "0.1.0"\ndependencies = [\n'
start = text.find(head)
if start < 0:
    problems.append("Cargo.lock: no dependency list of semio-framework-repo-mcp")
else:
    start += len(head)
    end = text.index("]\n", start)
    names = sorted({*text[start:end].splitlines(), ' "semio-framework-repo-outcome",'}, key=lambda name: name.strip(' ",'))
    writes[lock] = text[:start] + "".join(name + "\n" for name in names) + text[end:]

edit(BUILD / "🧬️schema/🏗️build-surface.json", '        "allowEmpty": { "description": "Preserve an empty string as a literal argument inside the non-empty argv array.", "const": true }\n', '        "allowEmpty": { "description": "Preserve an empty string as a literal argument inside the non-empty argv array.", "const": true },\n        "refuse": { "description": "Words the tool never passes on; the command line accepts them from a person.", "type": "array", "minItems": 1, "uniqueItems": true, "items": { "type": "string", "pattern": "^--[a-z][a-z-]*$" } }\n')
edit(surface_ts, "return { projection: golden.vectors.map((vector: any) => ({ id: vector.id, valid: compiled.get(vector.tool)!(vector.arguments) === true })) };", """const refused = (vector: any): boolean => (policy.tools.find((spec: any) => toolName(spec) === vector.tool)?.positional ?? []).some((positional: any) => (positional.refuse ?? []).some((flag: string) => (vector.arguments[positional.name] ?? []).some((word: string) => word === flag || word.startsWith(`${flag}=`))));
        return { projection: golden.vectors.map((vector: any) => ({ id: vector.id, valid: compiled.get(vector.tool)!(vector.arguments) === true && !refused(vector) })) };""")
edit(BUILD / "🧪️tests/🧫️fixtures/🏗️build-surface.json", '  "vectors": [\n', '  "vectors": [\n    {"id":"a merging landing is for a person","tool":"land","arguments":{"words":["--rebase","./stage"]},"valid":false,"error":"words must not hold --rebase: a person runs it on the command line\\nwords darf --rebase nicht enthalten: eine Person führt das auf der Befehlszeile aus"},\n')

# 🎯️ Goals change only on a developer's instruction.
descriptions = M / "🔌️mcp/🖼️assets/🔣️descriptions.json"
import re
text = writes.get(descriptions) or descriptions.read_text()
def developer(match):
    return re.sub(r'(": "[^"\n]*\.)"', r'\1 Only on an explicit instruction of a developer."', match[0])
text, found = re.subn(r'"tool_goal_(?:close|open|reopen)": \{\n(?:      .*\n)+?    \}', developer, text)
if found != 3:
    problems.append(f"{descriptions}: expected 3 goal tools, found {found}")
writes[descriptions] = text

if problems:
    raise SystemExit("\n".join(problems))
if "--apply" in sys.argv:
    for path, text in writes.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
print(len(writes), "files", "written" if "--apply" in sys.argv else "checked")
