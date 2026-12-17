"""Compile the native route catalogue and check the exact route selectors against the public fixture."""

import json
import os
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile

cli, build, ticket, bun = (Path(arg).resolve() for arg in sys.argv[1:])
repo = Path.cwd()
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
compiler = [
    str(toolchain / "bin/rustc"), "--edition=2021", "-Zunstable-options",
    "-Clinker-flavor=darwin-lld", f"-Clinker={linker}", "-L", f"dependency={archive}",
]
for crate in ("serde", "serde_json"):
    for kind in ("rmeta", "rlib"):
        [artifact] = archive.glob(f"lib{crate}-*.{kind}")
        compiler.append(f"--extern={crate}={artifact}")

env = dict(os.environ, SDKROOT="/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk")
fixture = cli / "🧪️tests/🧫️fixtures/🚪️entrypoint/query-route.json"
entry = cli / "🧭️repo-cli/🚪️entrypoint/🦀️.rs"
options = cli / "🧭️repo-cli/🔖️version/build_options.rs"
version = options.with_name("🦀️.rs")
catalogue = build / "🗂️queries/🏭️catalogues/🦀️.rs"
door = build / "🚪️door"
target = cli / "📦️packages/🦀️rust"

def quoted(path):
    return json.dumps(str(path), ensure_ascii=False)

def function(source, name):
    return re.search(r"^(?:pub(?:\(super\))? )?fn " + name + r"\(.*?^\}", source, re.M | re.S)[0]

with tempfile.TemporaryDirectory(prefix="lq-", dir=ticket / "🗑️generated") as temporary:
    staging = Path(temporary).resolve()
    generator = staging / "generator.rs"
    generator.write_text(f'#[path={quoted(catalogue)}] mod catalogues;\n'
                         'fn main() { catalogues::write(std::path::Path::new(&std::env::args().nth(1).unwrap())); }\n')
    subprocess.run([*compiler, str(generator), "-o", str(staging / "g")], env=env, check=True)
    subprocess.run([staging / "g", staging], cwd=target, env=env, check=True, stdout=subprocess.DEVNULL)
    generated = (staging / "build-verbs.rs").read_text()
    generated_rules = [
        re.search(r"^(?:pub\(super\) )?fn " + name + r"\(.*?^\} \}", generated, re.M | re.S)[0]
        for name in ("local_native_query", "query_route")
    ]
    selectors = [
        function(entry.read_text(), name) for name in
        ("native_build_operation_index", "native_build_owner", "route_subcommand", "is_local_native_query")
    ]
    probe = staging / "probe.rs"
    probe.write_text("\n".join([
        f'#[path={quoted(options)}] mod build_options;',
        function(version.read_text(), "build_value_option"),
        function(version.read_text(), "build_operation_index"),
        *[source.replace("super::version::build_options", "build_options") for source in selectors],
        *[source.removeprefix("pub(super) ") for source in generated_rules],
        'fn main() {',
        f'let rows: serde_json::Value = serde_json::from_str(include_str!({quoted(fixture)})).unwrap();',
        'for row in rows.as_array().unwrap() {',
        'let args: Vec<String> = serde_json::from_value(row["args"].clone()).unwrap();',
        'assert_eq!(is_local_native_query(&args), row["localNative"] == true, "{args:?}");',
        'assert_eq!(query_route(native_build_owner(&args).unwrap(), route_subcommand(&args)), row["query"] == true, "{args:?}");',
        '} println!("{} Rust route vectors passed", rows.as_array().unwrap().len()); }',
    ]))
    subprocess.run([*compiler, str(probe), "-o", str(staging / "p")], env=env, check=True)
    subprocess.run([staging / "p"], env=env, check=True)

source = (cli / "🚪️entrypoint/🦀️.rs").read_text()
order = [source.index(token) for token in (
    "consent_door::gate(root", "run_native_verify", "let local_query", "if local_query",
    'phase("mesh.ensure"', "repo_cli::install_flight", "unicode_root && !local_query", "selection.entrypoint",
)]
assert order == sorted(order)
assert "if promotion_requested" in function(entry.read_text(), "run_native_build")
subprocess.run([compiler[0], "-Zunpretty=ast-tree", "--edition=2021", "--crate-name", "frontend",
                cli / "🚪️entrypoint/🦀️.rs"], cwd=repo, check=True, stdout=subprocess.DEVNULL)

rules = json.loads((door / "🔣️.json").read_text())["localNativeQueries"]
catalog = json.loads((build / "⚙️operations/🔣️catalog.json").read_text())["operations"]
db = sqlite3.connect(":memory:")
db.execute("create table queries(name text, verb text, effect text, native int, local int, primary key(name, verb))")
db.executemany("insert into queries values (?, ?, ?, ?, 0)", (
    (op["name"], sub["name"], sub.get("effect", op["effect"]), len(op.get("nativeHandlers", [])))
    for op in catalog for sub in op.get("subcommands", [])
))
for r in rules:
    changed = db.execute("update queries set local=1 where name=? and verb=? and effect='query' and native>0 and local=0",
                         (r["operation"], r["subcommand"]))
    assert changed.rowcount == 1, r
selectors = {"--language", "--tool", "--workers", "--graph-policy"}
def positional(args):
    args = iter(args)
    for word in args:
        if word == "--":
            break
        name, sep, _ = word.partition("=")
        if name in selectors:
            if not sep and next(args, "--").startswith("-"):
                break
        elif not word.startswith("-") and word != "build":
            yield word
rows = json.loads(fixture.read_text())
for row in rows:
    tokens = list(positional(row["args"]))[:2]
    selected = len(tokens) == 2 and db.execute("select 1 from queries where name=? and verb=? and local=1", tokens).fetchone() is not None
    assert selected == row.get("localNative", False), row
print(f"{len(rows)} SQLite route vectors agreed", flush=True)
subprocess.run([bun, "test", "./" + str((door / "🧪️tests/🟦️.ts").relative_to(repo))], cwd=repo, check=True)
