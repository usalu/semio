"""Verify the compiled native and managed tools help against the portable fixtures."""

from hashlib import file_digest
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


ticket = Path(__file__).resolve().parent
compiler, sdk, capsule = (Path(arg).resolve(strict=True) for arg in sys.argv[1:4])
audit_reads = sys.argv[4:] == ["--audited-reads"]
fleet_mesh = sys.argv[4:] == ["--fleet-mesh"]
fleet_hostname = sys.argv[4:] == ["--fleet-hostname"]
cache_cas = sys.argv[4:] == ["--cache-cas"]
assert audit_reads or fleet_mesh or fleet_hostname or cache_cas or not sys.argv[4:]
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
archives = capsule / "files"
serde_json, = archives.glob("libserde_json-*.rlib")
serde_artifacts = (serde_json.with_suffix(".rmeta"), serde_json)
for artifact in serde_artifacts:
    with artifact.open("rb") as stream:
        assert not artifact.is_symlink() and file_digest(stream, "sha256").hexdigest() == roster[artifact.name]
target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True, timeout=15).strip())
linker = target_lib.parent / "bin/rust-lld"
base = [compiler, "--edition=2021", "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"]
modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules").resolve(strict=True)
build = modules / "📚️library/🏗️build/⚙️operations"
cli = modules / "⌨️cli/🧭️repo-cli"
fixtures = build / "🧪️tests/🧫️fixtures"
def read(path):
    return json.loads(path.read_bytes())

catalogue = build / "🔣️catalog.json"
authored = read(catalogue)
assert read(build / "🗜️runtime/🔣️.json") == authored
help_fields = ("name", "synopsis", "flags", "examples", "summary", "subcommands", "notes")
assert read(build / "📖️help/🗜️runtime/🔣️.json") == {
    **authored, "operations": [{key: row[key] for key in help_fields if key in row} for row in authored["operations"]]
}
scopes = read(fixtures / "🧭️scoping/🔣️.json")["scopedSubcommands"]
cases = [row for row in scopes if row["operation"] == "tools"]
assert {row["subcommand"] for row in cases} == {"verify", "list", "exec"}
tool_pages = [f"tools {row['subcommand']}" for row in cases]
scoped_cases = {f"{row['operation']} {row['subcommand']}": row for row in scopes}
snapshots = read(fixtures / "📖️help/🔣️.json")["snapshots"]
quote = lambda value: json.dumps(str(value), ensure_ascii=False)
generator = cli / "📖️help/🏭️catalogue/🦀️.rs"
tree = cli / "🌳️command-tree/root.json"
launcher = modules / "🚀️launcher/🗂️registry/🔣️.json"
languages = authored["languages"]
if audit_reads:
    pages = ["root", "cache", "cache status", "capacity", "capacity status", "fleet", "fleet why-not-ready"]
elif fleet_mesh:
    pages = ["fleet mesh", "fleet status", "fleet why-not-ready"]
elif fleet_hostname:
    pages = ["fleet hostname", "fleet status", "fleet mesh"]
elif cache_cas:
    pages = ["cache cas", "cache", "cache status"]
else:
    pages = tool_pages
requests = [(lang, key) for lang in languages for key in pages]
routes = []
for key in pages:
    operation, _, subcommand = ("" if key == "root" else key).partition(" ")
    subcommand = f"Some({quote(subcommand)})" if subcommand else "None"
    routes.append(f"({quote(operation)}, {subcommand})")

with tempfile.TemporaryDirectory(prefix="vh-", dir=ticket / "🗑️generated") as temporary:
    scratch = Path(temporary)
    env = dict(os.environ, SDKROOT=str(sdk), TMPDIR=temporary, TMP=temporary, TEMP=temporary)
    generate = scratch / "generate.rs"
    generate.write_text(f'''
#[path = {quote(generator)}] mod help;
fn main() {{
    let output = std::env::args_os().nth(1).unwrap();
    help::write(output.as_ref(), include_str!({quote(tree)}), include_str!({quote(launcher)}));
}}
''')
    gen = scratch / "generate"
    subprocess.run([*base, f"-Ldependency={archives}", *(f"--extern=serde_json={artifact}" for artifact in serde_artifacts),
                    generate, "-o", gen],
                   env=env, timeout=45, check=True)
    subprocess.run([gen, scratch], env=env, timeout=15, check=True)
    render = scratch / "render.rs"
    render.write_text(f'''
include!("build-help.rs");
fn main() {{
    for language in [{", ".join(map(quote, languages))}] {{
        for (operation, subcommand) in [{", ".join(routes)}] {{
            let page = if operation.is_empty() {{
                let (root, length, _) = root_help(language);
                &root[..length]
            }} else {{
                operation_help(operation, subcommand, language).unwrap()
            }};
            print!("{{}}{{}}", page, char::from(0));
        }}
    }}
}}
''')
    native = scratch / "render"
    subprocess.run([*base, "-Adead_code", render, "-o", native], env=env, timeout=45, check=True)
    native_pages = subprocess.check_output([native], env=env, text=True, timeout=15).rstrip("\0").split("\0")
    managed = scratch / "managed.ts"
    managed.write_text(f'''
import {{ renderBuildHelpV1 }} from {quote(build / "📖️help/🟦️.ts")};
import catalogue from {quote(catalogue)} with {{ type: "json" }};
const pages = {json.dumps(requests)}.map(([language, key]) => {{
  const [operation, subcommand] = key.split(" ");
  return renderBuildHelpV1(catalogue, key === "root" ? {{}} : {{operation, subcommand}}, language);
}});
console.log(JSON.stringify(pages));
''')
    managed_pages = json.loads(subprocess.check_output(["bun", managed], env=env, text=True, timeout=20))

assert native_pages == managed_pages

def audited_lines(key, language, lines):
    remaining = list(lines)
    if key in {"root", "fleet"}:
        index, = (i for i, line in enumerate(remaining) if line.lstrip().startswith("--what="))
        assert remaining[index + 1].lstrip().startswith("fleet collect:")
        del remaining[index:index + 2]
    if key == "fleet":
        index, = (i for i, line in enumerate(remaining) if re.search(r"^  repo fleet collect \S+ --what=leaked-(images|processes) --dry-run$", line))
        del remaining[index:index + 2]
    if key in {"capacity", "capacity status"}:
        capacity = next(row for row in authored["operations"] if row["name"] == "capacity")
        note, = (entry[language] for entry in capacity["notes"] if "fewer disk images" in entry["en"])
        index, = (i for i, line in enumerate(remaining) if line.startswith("  - " + note[:70]))
        del remaining[index]
    return remaining

for page, (language, key) in zip(native_pages, requests, strict=True):
    actual, expected = page.splitlines(), snapshots[language][key]
    if audit_reads:
        assert audited_lines(key, language, actual) == audited_lines(key, language, expected), (language, key)
        continue
    assert actual == expected, (language, key)
    if key not in scoped_cases:
        continue
    row = scoped_cases[key]
    options = re.findall(r"^  (?:-\w, )?(--[a-z][a-z-]+)", page, re.MULTILINE)
    assert [option for option in options if option not in {"--tool", "--workers", "--help", "--language"}] == row["flags"]
    assert all(f"  {command}" in page for command in row["examples"])
    assert all(f"  {command}" not in page for command in row["excludedExamples"])
print(f"Native compiled help and Bun matched {len(native_pages)} scoped bilingual snapshots and both embedded catalogues.")
