"""↩️ Turn 15 wiring of the returns check, by anchors so that earlier turns may have moved the lines: run from the root of the tree, without --apply it only says whether every anchor holds and writes nothing. All edits are computed before any file is written, and an edit already there is left alone."""
import re
import sys

M = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
COMMIT = M + "📚️library/🎛️commands/📝️commit/"
PREFLIGHT = M + "📚️library/🏗️build/🩺️preflight/⌨️command/"
TEXT = {}
MISSING = []


def read(path):
    """📖️ The text of a file as edited so far."""
    if path not in TEXT:
        with open(path, newline="", encoding="utf-8") as handle:
            TEXT[path] = handle.read()
    return TEXT[path]


def place(path, anchor, block, after=False):
    """📌️ Puts a block before or after the one place where the anchor stands."""
    text = read(path)
    if block in text:
        return
    if text.count(anchor) != 1:
        MISSING.append(f"{path}: {text.count(anchor)} x {anchor.strip()[:90]!r}")
        return
    TEXT[path] = text.replace(anchor, anchor + block if after else block + anchor)


def locked(name, dependencies):
    """🔒️ Adds dependencies to one package of Cargo.lock, in Cargo's sorted order."""
    text = read("Cargo.lock")
    found = re.search(r'\[\[package\]\]\nname = "%s"\nversion = "[^"]+"\ndependencies = \[\n((?: [^\n]*\n)*)\]\n' % re.escape(name), text)
    if not found:
        MISSING.append(f"Cargo.lock: no package {name} with dependencies")
        return
    rows = sorted({*found[1].splitlines(), *(f' "{dependency}",' for dependency in dependencies)}, key=lambda row: row.split('"')[1])
    TEXT["Cargo.lock"] = text[: found.start(1)] + "".join(row + "\n" for row in rows) + text[found.end(1) :]


def locked_package(name, block):
    """📦️ Adds the Cargo.lock entry of a new workspace package at its sorted place."""
    text = read("Cargo.lock")
    if f'name = "{name}"\n' in text:
        return
    for found in re.finditer(r'\[\[package\]\]\nname = "([^"]+)"\n', text):
        if found[1] > name:
            TEXT["Cargo.lock"] = text[: found.start()] + block + text[found.start() :]
            return
    MISSING.append(f"Cargo.lock: no place for {name}")


GIT = M + "🤝️shared-worktree/🌿️git/📦️packages/🦀️rust"
place("Cargo.toml", f'    "{GIT}",\n', f'    "{M}🤝️shared-worktree/↩️returns/📦️packages/🦀️rust",\n', after=True)

locked_package("semio-framework-repo-returns", '[[package]]\nname = "semio-framework-repo-returns"\nversion = "0.1.0"\ndependencies = [\n "semio-framework-replica-git",\n "serde",\n "serde_json",\n]\n\n')
for manifest in (COMMIT + "📦️packages/🦀️rust/Cargo.toml", PREFLIGHT + "📦️packages/🦀️rust/Cargo.toml"):
    locked(re.search(r'^name = "([^"]+)"', read(manifest), re.M)[1], ["semio-framework-replica-git", "semio-framework-repo-returns"])

for manifest, up, anchor in (
    (COMMIT + "📦️packages/🦀️rust/Cargo.toml", "../../../../../", "semio-framework-repo-commit-core = "),
    (PREFLIGHT + "📦️packages/🦀️rust/Cargo.toml", "../../../../../../", "semio-framework-repo-limits-command = "),
):
    place(manifest, anchor, f'semio-framework-replica-git = {{ path = "{up}🤝️shared-worktree/🌿️git/📦️packages/🦀️rust" }}\nsemio-framework-repo-returns = {{ path = "{up}🤝️shared-worktree/↩️returns/📦️packages/🦀️rust" }}\n')

place(COMMIT + "🦀️.rs", '#[path = "🪙️micro-commit/🦀️.rs"]\n', '#[path = "🚫️returns-gate/🦀️.rs"]\npub mod returns_gate;\n')
MICRO = COMMIT + "🪙️micro-commit/🦀️.rs"
place(MICRO, "    let bullets = normalize_bullet_lines(&input);\n", "    if !bullets.is_empty() {\n        if let Some(code) = super::returns_gate::refusal(session) { return Ok(code); }\n    }\n", after=True)
place(MICRO, '        _ => {\n            session.say("micro.usage", &[]);\n', '        "explain" => Ok(super::returns_gate::declare(session, segments, &contributor.alias)),\n')

place(PREFLIGHT + "📖️texts/🔣️.json", '  "host": {', '  "returns": {"en": "files returning to an earlier version", "de": "auf einen früheren Stand zurückgekehrte Dateien"},\n  "history": {"en": "indexing history {done}/{total}", "de": "Verlauf erfassen {done}/{total}"},\n  "comparing": {"en": "comparing changed files {done}/{total}", "de": "geänderte Dateien vergleichen {done}/{total}"},\n')
place(PREFLIGHT + "🧬️schema/🔣️.json", '        "judging"\n      ],', '        "returns",\n        "history",\n        "comparing",\n')
place(PREFLIGHT + "🧬️schema/🔣️.json", '        "judging": {\n', "".join(f'        "{key}": {{\n          "$ref": "#/definitions/Pair"\n        }},\n' for key in ("returns", "history", "comparing")))

COMMAND = PREFLIGHT + "🦀️.rs"
place(COMMAND, "use semio_framework_repo_cli_launcher_context::", "use semio_framework_replica_git::runner::Process;\n")
place(COMMAND, "use serde_json::Value;\n", "use semio_framework_repo_returns as returns;\n")
STEP = '''fn returns_step(language: Option<&str>, root: &Path, watch: &Watch) -> io::Result<Outcome> {
    let spoken = |key: &str| match language { Some(language) => vec![returns::texts::line(language, key, &[])], None => vec![returns::texts::line("en", key, &[]), returns::texts::line("de", key, &[])] };
    let found = returns::scan::scan(&Process, root, "HEAD", returns::scan::Side::Worktree, Some(Duration::from_secs(10)), &mut |stage| {
        let (key, done, total) = match stage { returns::scan::Stage::History { done, total } => ("history", done, total), returns::scan::Stage::Files { done, total } => ("comparing", done, total) };
        watch.stage(key, vec![("done", done.to_string()), ("total", total.to_string())]);
    }, &|| watch.stopped());
    let findings = match found {
        Ok(returns::scan::Scanned::Found(findings)) => findings,
        Ok(returns::scan::Scanned::Indexing { unread }) => {
            let unread = unread.to_string();
            let languages = language.map_or_else(|| vec!["en", "de"], |language| vec![language]);
            return Ok(Outcome::Passed(languages.iter().map(|language| returns::texts::line(language, "pending", &[("unread", &unread)])).collect()));
        }
        Err(error) if error.kind() == io::ErrorKind::Interrupted => return Err(error),
        Err(_) => return Ok(Outcome::Passed(spoken("unavailable"))),
    };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |span| span.as_secs());
    let lines: Vec<String> = language.map_or_else(|| vec!["en", "de"], |language| vec![language]).iter().flat_map(|language| returns::texts::lines(language, &findings, now)).collect();
    Ok(if findings.iter().any(|finding| finding.explained.is_none()) { refusal(language, &lines) } else { Outcome::Passed(lines) })
}

'''
place(COMMAND, "fn host_step(", STEP)
text = read(COMMAND)
if "returns_step(language, root, watch)) }" not in text:
    host = re.search(r'^( *)Step \{ name: "host",[^\n]*\n', text, re.M)
    if host:
        TEXT[COMMAND] = text[: host.start()] + f'{host[1]}Step {{ name: "returns", run: Box::new(move |watch: &Watch| returns_step(language, root, watch)) }},\n' + text[host.start() :]
    else:
        MISSING.append(f"{COMMAND}: no step row named host")

if MISSING:
    sys.exit("\n".join(MISSING))
if "--apply" in sys.argv:
    for path, text in TEXT.items():
        with open(path, "w", newline="", encoding="utf-8") as handle:
            handle.write(text)
print(f"{len(TEXT)} files: every anchor holds")
