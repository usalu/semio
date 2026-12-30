# 🔌️ Wires the native developer tools in during turn 12: manifests, entrypoint, declarations, bootstrap, dashboard journey, READMEs.
# Run from the repository root: python3 -I <this file> [--check]. Every replacement must match exactly once; nothing is written unless all do.
import json, pathlib, sys

REPO = "🧰️framework/🛍️products/🦑️repo/🔨️modules"
TOOLS = f"{REPO}/💻️client/🛠️developer-tools"
CLI = f"{REPO}/⌨️cli"
PACKAGE = "semio-framework-repo-developer-tools"
files, problems = {}, []

def read(path):
    if path not in files: files[path] = pathlib.Path(path).read_text(encoding="utf-8")
    return files[path]

def replace(path, old, new, done=None):
    text = read(path)
    if (done or new) in text: return
    if text.count(old) != 1: problems.append(f"{path}: {text.count(old)} matches of {old[:80]!r}")
    else: files[path] = text.replace(old, new)

generation = f'    "{REPO}/💻️client/🔌️mcp/📥️installation/🧬️generation/📦️packages/🦀️rust",\n'
replace("Cargo.toml", generation, generation + f'    "{TOOLS}/📦️packages/🦀️rust",\n', f'"{TOOLS}/📦️packages/🦀️rust"')

manifest = f"{CLI}/📦️packages/🦀️rust/Cargo.toml"
line = "semio-framework-repo-dashboard = "
replace(manifest, line, f'{PACKAGE} = {{ path = "../../../💻️client/🛠️developer-tools/📦️packages/🦀️rust" }}\n{line}', PACKAGE)

entry = f"{CLI}/🚪️entrypoint/🦀️.rs"
replace(entry, "    entrypoint::order_repository_prefix(&mut original)", "    take_offline_flag(&mut original);\n    entrypoint::order_repository_prefix(&mut original)", "take_offline_flag(&mut original);")
replace(entry, "fn finish(code: i32) -> ! {", "/// 🔌️ `repo --offline` before the command switches every download off for this process and its children.\nfn take_offline_flag(original: &mut Vec<OsString>) {\n    let mut index = 0;\n    let mut flagged = false;\n    while let Some(word) = original.get(index).and_then(|word| word.to_str()) {\n        if word == \"--offline\" { original.remove(index); flagged = true; continue; }\n        if matches!(word, \"--repo\" | \"--language\") { index += 2; continue; }\n        if !word.starts_with('-') { break; }\n        index += 1;\n    }\n    if flagged { std::env::set_var(\"SEMIO_REPO_DOWNLOADS\", \"off\"); }\n    if std::env::var(\"SEMIO_REPO_DOWNLOADS\").is_ok_and(|value| value.trim().eq_ignore_ascii_case(\"off\")) {\n        std::env::set_var(\"CARGO_NET_OFFLINE\", \"true\");\n        std::env::set_var(\"UV_OFFLINE\", \"1\");\n    }\n}\n\nfn finish(code: i32) -> ! {", "fn take_offline_flag")
replace(entry, "    let unicode = unicode_prefix == arguments.len();\n",
        "    let unicode = unicode_prefix == arguments.len();\n    if unicode && unicode_root {\n        if let Some(code) = repo_cli::developer_tools(&argv, root.as_deref()) { finish(code); }\n    }\n", "repo_cli::developer_tools(")

facade = f"{CLI}/🧭️repo-cli/🦀️.rs"
anchor = "/// 📣️ Writes diagnostic bytes straight to the terminal of this process.\n"
replace(facade, anchor, "/// 🛠️ `repo git`, `repo terminal`, `repo debug` and `repo debugger` in the selected checkout, else the one around the working directory, else there.\npub fn developer_tools(arguments: &[String], selected: Option<&std::path::Path>) -> Option<i32> {\n    let directory = std::env::current_dir().ok()?;\n    let root = selected.map(std::path::Path::to_path_buf).or_else(|| semio_framework_repo_workspace::select_repo_root(&directory, None).ok()).unwrap_or(directory);\n    semio_framework_repo_developer_tools::try_run(arguments, &root, &mut semio_framework_repo_developer_tools::Streams { out: &mut std::io::stdout(), err: &mut std::io::stderr() })\n}\n\n" + anchor, "pub fn developer_tools(")

lock = read("Cargo.lock")
if f'name = "{PACKAGE}"' not in lock:
    deps = ["libc", "semio-framework-process-owned-child", "semio-framework-replica-git", "semio-framework-runtime-language", "semio-framework-schema-validator", "semio-ui-tui-core", "serde_json"]
    entry = f'[[package]]\nname = "{PACKAGE}"\nversion = "0.1.0"\ndependencies = [\n' + "".join(f' "{name}",\n' for name in deps) + "]\n\n"
    names = [line[8:-1] for line in lock.splitlines() if line.startswith('name = "')]
    after = next(name for name in names if name.startswith("semio-") and name > PACKAGE)
    replace("Cargo.lock", f'[[package]]\nname = "{after}"\n', entry + f'[[package]]\nname = "{after}"\n', "\0")
    start = files["Cargo.lock"].index('name = "semio-framework-repo-cli"\n')
    end = files["Cargo.lock"].index("]\n", start)
    block = files["Cargo.lock"][start:end]
    listed = block.splitlines(True)
    first = next(i for i, line in enumerate(listed) if line.startswith(' "')) 
    entries = sorted(listed[first:] + [f' "{PACKAGE}",\n'])
    files["Cargo.lock"] = files["Cargo.lock"][:start] + "".join(listed[:first] + entries) + files["Cargo.lock"][end:]

L = lambda en, de: {"en": en, "de": de}
def text(name, en, de, **more): return {"name": name, "type": "text", "usage": L(en, de), **more}
def number(name, en, de): return {"name": name, "type": "int", "usage": L(en, de)}
def leaf(usage, en, de, effects, mcp, flags):
    row = {"usage": usage, "summary": L(en, de), "raw": True, "effects": effects, "mcp": mcp}
    if flags: row["flags"] = flags
    return row
PATH_FLAG = text("path", "Workspace-relative path", "Workspace-relative Pfadangabe")
REVISION = text("revision", "Revision or range", "Revision oder Bereich")
PAGE = text("page", "auto, off or rows per screen", "auto, off oder Zeilen je Bildschirm")
AGENT = {"derived": {"omit": ["page"]}}
PERSON = L("Starts an interactive program in the terminal of a person.", "Startet ein interaktives Programm im Terminal einer Person.")
DECLARED = [
    {"usage": "git", "summary": L("Read the repository with git, changing nothing", "Das Repository mit git lesen, ohne etwas zu ändern"), "children": [
        leaf("status", "Show changed and untracked files", "Geänderte und unversionierte Dateien zeigen", ["reads"], AGENT, [PATH_FLAG, text("untracked", "normal, all or no", "normal, all oder no"), PAGE]),
        leaf("diff", "Show changes page by page", "Änderungen seitenweise zeigen", ["reads"], AGENT, [PATH_FLAG, text("area", "worktree or staged", "worktree oder staged"), REVISION, PAGE]),
        leaf("history", "Show commits", "Commits zeigen", ["reads"], AGENT, [PATH_FLAG, REVISION, number("count", "Number of commits", "Anzahl der Commits"), PAGE]),
        leaf("show", "Inspect one revision", "Eine Revision ansehen", ["reads"], AGENT, [PATH_FLAG, REVISION, text("view", "summary or patch", "summary oder patch"), PAGE]),
        leaf("blame", "Show who changed each line", "Zeigen, wer welche Zeile änderte", ["reads"], AGENT, [text("file", "Workspace-relative file", "Workspace-relative Datei", required=True), REVISION, number("line", "First line", "Erste Zeile"), number("count", "Number of lines", "Anzahl der Zeilen"), PAGE])]},
    leaf("terminal", "Open a shell in the workspace", "Eine Shell im Workspace öffnen", ["reads", "writes", "person"], {"excluded": PERSON}, [text("directory", "Working directory", "Arbeitsverzeichnis"), text("shell", "system, bash, zsh, powershell or cmd", "system, bash, zsh, powershell oder cmd")]),
    leaf("debug", "Debug a program with a fixed profile", "Ein Programm mit einem festen Profil debuggen", ["reads", "writes", "person"], {"excluded": PERSON}, [text("profile", "Debugger profile", "Debugger-Profil"), text("program", "Workspace-relative program", "Workspace-relatives Programm", required=True), text("directory", "Working directory", "Arbeitsverzeichnis"), text("arguments", "Program arguments as a JSON list", "Programmargumente als JSON-Liste")]),
    {"usage": "debugger", "summary": L("Inspect and set up debuggers", "Debugger prüfen und einrichten"), "children": [
        leaf("list", "List installed debugger profiles", "Installierte Debugger-Profile auflisten", ["reads"], {"derived": {}}, []),
        leaf("setup", "Verify LLDB and install it after confirmation", "LLDB prüfen und nach Bestätigung installieren", ["reads", "writes", "remote", "person"], {"excluded": L("Downloads software after a person confirms.", "Lädt Software, nachdem eine Person es bestätigt hat.")}, [])]},
]

TREE = f"{CLI}/🧭️repo-cli/🌳️command-tree"
tree = f"{TREE}/🦀️.rs"
if "const ACTIONS" not in read(tree): problems.append("the one-catalogue declaration (turn 10) is not in the tree yet")
else:
    root_path = f"{TREE}/root.json"
    declared = json.loads(read(root_path))
    if not any(node["usage"] == "git" for node in declared):
        text_before = read(root_path)
        end = text_before.rstrip().rfind("]")
        added = ",\n".join("  " + json.dumps(node, ensure_ascii=False) for node in DECLARED)
        files[root_path] = text_before[:end].rstrip() + ",\n" + added + "\n]\n"
    bound = "".join(f'    ("{path}", developer),\n' for path in ["git status", "git diff", "git history", "git show", "git blame", "terminal", "debug", "debugger list", "debugger setup"])
    replace(tree, '    ("graphql", verbs::graphql),\n', bound + '    ("graphql", verbs::graphql),\n', '("git status", developer)')
    replace(tree, "fn registered(path: &[&str])", "/// 🛠️ The developer tools; the entrypoint serves them first, this binding serves help and in-process calls.\nfn developer(invocation: &mut semio_framework_repo_cli_command_framework::Invocation<'_>) -> Result<(), semio_framework_repo_cli_command_framework::CliError> {\n    let mut words: Vec<String> = invocation.parsed.chain.iter().skip(1).map(|command| command.name().to_owned()).chain(invocation.parsed.positional.iter().cloned()).collect();\n    if let Some(language) = invocation.parsed.explicit_language() { words.extend([\"--language\".to_owned(), language.to_owned()]); }\n    let done = semio_framework_repo_developer_tools::try_run(&words, invocation.repo_root.path(), &mut semio_framework_repo_developer_tools::Streams { out: &mut *invocation.out, err: &mut *invocation.err });\n    match done {\n        Some(0) => Ok(()),\n        Some(code) => Err(semio_framework_repo_cli_command_framework::CliError::Exit(code)),\n        None => invocation.show_help(),\n    }\n}\n\nfn registered(path: &[&str])", "fn developer(invocation")
    tree_manifest = f"{TREE}/📦️packages/🦀️rust/Cargo.toml"
    anchor = "semio-framework-repo-cli-verbs = "
    replace(tree_manifest, anchor, f'{PACKAGE} = {{ path = "../../../../../💻️client/🛠️developer-tools/📦️packages/🦀️rust" }}\n{anchor}', PACKAGE)
    listed = read("Cargo.lock")
    start = listed.index('name = "semio-framework-repo-cli-command-tree"\n')
    end = listed.index("]\n", start)
    if PACKAGE not in listed[start:end]:
        rows = listed[start:end].splitlines(True)
        first = next(i for i, row in enumerate(rows) if row.startswith(' "'))
        files["Cargo.lock"] = listed[:start] + "".join(rows[:first] + sorted(rows[first:] + [f' "{PACKAGE}",\n'])) + listed[end:]

project_path = f"{TOOLS}/📋️project.json"
project = json.loads(read(project_path))
if "git-status" in project["targets"]:
    words = {"git-status": ["git", "status"], "git-diff": ["git", "diff"], "git-history": ["git", "history"], "git-show": ["git", "show"], "git-blame": ["git", "blame"], "terminal": ["terminal"], "debug": ["debug"], "debuggers": ["debugger", "list"], "setup-debugger": ["debugger", "setup"]}
    page = {"id": "page", "kind": "choice", "default": "auto", "title": {"en": "Paging", "de": "Seitenweise"},
            "description": {"en": "Stop after each screen (Enter continues, q stops), or stream everything.", "de": "Nach jeder Bildschirmseite anhalten (Enter weiter, q Ende) oder alles durchlaufen lassen."},
            "values": [{"id": "auto", "args": ["--page", "auto"]}, {"id": "off", "args": ["--page", "off"]}]}
    tools = []
    for name, command in words.items():
        target = project["targets"].pop(name)
        dashboard = target["metadata"]["semio"]["dashboard"]
        tool = {"id": name, "verb": dashboard["verb"], "title": dashboard["title"], "description": dashboard["description"], "command": ["repo", *command]}
        if name in ("terminal", "debug"): tool["continuous"] = True
        tool["parameters"] = dashboard["parameters"] + ([page] if command[0] == "git" else [])
        if name == "setup-debugger":
            tool["description"] = {"en": "Verify full LLDB startup; when it is missing, list every download with its source and install only after you confirm. Linux needs root or noninteractive sudo; Windows machine LLVM an elevated shell.",
                                   "de": "Vollständigen LLDB-Start prüfen; fehlt er, jeden Download mit Quelle nennen und erst nach Bestätigung installieren. Linux braucht root oder nichtinteraktives sudo; maschinenweites Windows-LLVM eine erhöhte Shell."}
        tools.append(tool)
    test = project["targets"]["test"]
    test["options"] = {"cwd": ".", "command": f"repo cargo test -p {PACKAGE}"}
    test["inputs"] = ["default", "^default", "testEnv", "cargoToolchain"]
    test["metadata"]["semio"]["dashboard"]["description"] = {"en": "Verify the shared cases against git and the fixed shell and debugger plans.", "de": "Die gemeinsamen Fälle gegen git und die festen Shell- und Debugger-Pläne prüfen."}
    project["metadata"] = {"semio": {"dashboard": {"tools": tools}}}
    files[project_path] = json.dumps(project, ensure_ascii=False, indent=2) + "\n"

bootstrap = f"{REPO}/🔩️native/🥾️bootstrap"
replace(f"{bootstrap}/🐚️.sh", '"$installed" run @semio-tech/repo-developer-tools:setup-debugger ||', '"$installed" debugger setup ||')
replace(f"{bootstrap}/🔵️.ps1", '@("run", "@semio-tech/repo-developer-tools:setup-debugger")', '@("debugger", "setup")')
toolchain = f"{bootstrap}/🧪️tests/🧰️toolchain/🟦️.ts"
replace(toolchain, "expect(windows).toContain('run\", \"@semio-tech/repo-developer-tools:setup-debugger\"');", "expect(windows).toContain('\"debugger\", \"setup\"');")
replace(toolchain, 'expect(windows.indexOf("setup-debugger")).toBeGreaterThan', 'expect(windows.indexOf(\'"debugger", "setup"\')).toBeGreaterThan')

replace(toolchain, '"run workspace:setup","run @semio-tech/repo-developer-tools:setup-debugger"];', '"run workspace:setup","debugger setup"];', '"run workspace:setup","debugger setup"];')
contracts = "🧪️tests/🧱️checked-in-asset-contracts/🟦️.ts"
replace(contracts, '"repo run @semio-tech/repo-developer-tools:setup-debugger"]', '"debugger setup"]')
replace(contracts, '''\'@("run", "@semio-tech/repo-developer-tools:setup-debugger")\'''', '''\'@("debugger", "setup")\'''')

dashboard = f"{REPO}/🎛️dashboard"
journeys = f"{dashboard}/🧪️tests/🧫️fixtures/🧭️journeys/🔣️.json"
replace(journeys, '      "command": [\n        "bun",\n        "{fixture-script}",\n        "terminal"\n      ],', '      "command": [\n        "repo",\n        "terminal"\n      ],')
text = read(journeys)
start = text.find('    "expectedArguments": {', text.find('"workspaceTerminal"'))
if start >= 0:
    end = text.find('"expectedLine"', start)
    files[journeys] = text[:start] + '    "expectedNotice": "[developer-tools] Terminal:",\n    ' + text[end:]
schema = f"{dashboard}/🧬️schema/🧭️journeys/🔣️.json"
replace(schema, '        "expectedArguments",\n        "expectedLine"\n', '        "expectedNotice",\n        "expectedLine"\n')
text = read(schema)
start = text.find('        "expectedArguments": {', text.find('    "workspaceTerminal": {'))
if start >= 0:
    end = text.find('        "expectedLine": {', start)
    files[schema] = text[:start] + '        "expectedNotice": {\n          "type": "string"\n        },\n' + text[end:]

workspace = f"{dashboard}/🤖️journey-driver/🏗️workspace/🦀️.rs"
replace(workspace, '        tool["command"][1] = fixture_script().display().to_string().into();\n        manifest',
        '        if tool["command"][0] == "bun" { tool["command"][1] = fixture_script().display().to_string().into(); }\n        manifest', 'if tool["command"][0] == "bun"')
replace(workspace, "    pub fn terminal_receipt_path(&self) -> PathBuf { self.runtime.join(\"t.json\") }\n", "", "\0") if "terminal_receipt_path(&self)" in read(workspace) else None
replace(workspace, '            ("JOURNEY_TERMINAL_RECORD".into(), self.terminal_receipt_path().display().to_string()),\n', "", "\0") if "JOURNEY_TERMINAL_RECORD" in read(workspace) else None
replace(workspace, "Uses the immutable production developer operation with a test-owned original invocation.", "Runs the production `repo terminal` as a declared tool.")
driver = f"{dashboard}/🤖️journey-driver/🧭️journeys/🦀️.rs"
replace(driver, 'term.wait_for("Running developer command: terminal", SLOW).unwrap();', 'term.wait_for(flow["expectedNotice"].as_str().unwrap(), SLOW).unwrap();')
text = read(driver)
start = text.find("    let received = wait_json(&ws.terminal_receipt_path()")
if start >= 0:
    end = text.find("    let raw = ws.ok(", start)
    files[driver] = text[:start] + text[end:]
fixture = f"{dashboard}/🧪️tests/🧫️fixtures/🧭️journeys/🏗️workspace/🟦️.ts"
text = read(fixture)
start = text.find('  } else if (mode === "terminal") {')
if start >= 0:
    end = text.find('  } else if (mode === "probe") {', start)
    files[fixture] = text[:start] + text[end:]

readme = "README.md"
for name, command in [("git-status", "git status"), ("git-diff", "git diff"), ("git-history", "git history"), ("git-show", "git show"), ("git-blame", "git blame"), ("terminal", "terminal"), ("debuggers", "debugger list"), ("setup-debugger", "debugger setup"), ("debug", "debug")]:
    cell = f"| `@semio-tech/repo-developer-tools:{name}` |"
    if cell in read(readme): replace(readme, cell, f"| `repo {command}` |", "\0")
tools_readme = f"{dashboard}/README.md"
for old, new in [("`@semio-tech/repo-developer-tools:git-status`, `git-diff`, `git-history`", "`repo git status`, `diff`, `history`"), ("`@semio-tech/repo-developer-tools:git-show`, `@semio-tech/repo-developer-tools:git-blame`", "`repo git show`, `repo git blame`"),
                 ("| `@semio-tech/repo-developer-tools:terminal` |", "| `repo terminal` |"), ("| `@semio-tech/repo-developer-tools:setup-debugger` |", "| `repo debugger setup` |"), ("| `@semio-tech/repo-developer-tools:debug` | Check `debuggers`", "| `repo debug` | Check `repo debugger list`")]:
    if old in read(tools_readme): replace(tools_readme, old, new, "\0")

if problems: sys.exit("\n".join(problems))
changed = [path for path, text in files.items() if text != pathlib.Path(path).read_text(encoding="utf-8")]
for path in changed:
    if "--check" not in sys.argv: pathlib.Path(path).write_text(files[path], encoding="utf-8")
    print(("would change " if "--check" in sys.argv else "changed ") + path)
