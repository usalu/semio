from pathlib import Path
import json
import re
import shutil
import subprocess
import sys

root = Path.cwd()
live = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
owner = live / "⌨️cli/🧭️repo-cli/📖️help"
generator = owner / "🏭️catalogue/🦀️.rs"
tree = owner.parent / "🌳️command-tree/root.json"
registry = live / "🚀️launcher/🗂️registry/🔣️.json"
fixture = live / "⌨️cli/🧪️tests/🧫️fixtures/🚪️entrypoint/implicit-help.json"
output = Path(__file__).parent / "🗑️generated/h"
lane = Path(sys.argv[1]).resolve()
serde_json = next(lane.glob("serde_json/*/out/libserde_json-*.rlib"))
artifact_dirs = [path for name in ("serde_core", "serde", "itoa", "memchr", "zmij")
                 for path in (lane / name).glob("*/out")]
assert len(artifact_dirs) >= 4
current = generator.read_text()
legacy = current.replace("pub fn root_help", "fn root_help").replace("pub fn help_flag", "fn help_flag")
legacy = legacy.replace("pub fn operation_help", "fn operation_help").replace("pub const HELP_", "const HELP_")
legacy = legacy.replace(
    '        let full = store_page(data, &full);\n        let words = store_page(data, &words);\n'
    '        writeln!(pages, "        {language:?} => ({full}, {}, {words}),", base.len()).unwrap();',
    '        writeln!(pages, "        {language:?} => ({full:?}, {}, {words:?}),", base.len()).unwrap();',
)
legacy = legacy.replace("let text = store_page(&mut data, &text);", "").replace("Some({text}),", "Some({text:?}),")
legacy = legacy.replace('    std::fs::write(out.join("build-help.txt"), data).expect("write UTF-8 build help");\n', "")
legacy = "\n".join(line for line in legacy.splitlines() if not line.startswith("//!"))
legacy = re.sub(r'(include_str!\(|#\[path = )"([^"]+)"',
                lambda match: match[1] + json.dumps(str((generator.parent / match[2]).resolve()), ensure_ascii=False),
                legacy)

def literal(path):
    return json.dumps(str(path), ensure_ascii=False)

def rust_string(value):
    def unicode_escape(match):
        if match[1]:
            return json.dumps(chr(int(match[1], 16)))[1:-1]
        if match[0] == r"\0":
            return r"\u0000"
        return match[0]
    return json.loads(re.sub(r"\\\\|\\u\{([0-9a-f]+)\}|\\0", unicode_escape, value))

source = f"""
#[path = {literal(generator)}]
mod current;
mod legacy {{
{legacy}
}}
fn main() {{
    current::write(std::path::Path::new({literal(output / "current")}), include_str!({literal(tree)}), include_str!({literal(registry)}));
    legacy::write(std::path::Path::new({literal(output / "legacy")}), include_str!({literal(tree)}), include_str!({literal(registry)}));
}}
"""
for variant in ("current", "legacy"):
    (output / variant).mkdir(parents=True, exist_ok=True)
try:
    probe = output / "generator"
    command = ["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc",
               "--edition=2021", "--crate-name=help_data_probe", "-C", "linker=/usr/bin/cc", "-C", "debuginfo=0",
               "--extern", f"serde_json={serde_json}", "-o", str(probe), "-"]
    for path in artifact_dirs:
        command.extend(["-L", f"dependency={path}"])
    subprocess.run(command, input=source, text=True, check=True)
    subprocess.run([probe], check=True)
    baseline = (output / "legacy/build-help.rs").read_text()
    lookup = (output / "current/build-help.rs").read_text()
    data = (output / "current/build-help.txt").read_bytes()
    assert (output / "legacy/build-help-index.json").read_bytes() == (output / "current/build-help-index.json").read_bytes()
    assert len(lookup.encode()) < 262144
    expected, base_offsets = [], []
    rust_literal = r'"(?:\\.|[^"\\])*"'
    for line in baseline.splitlines():
        if match := re.search(r"=> \((" + rust_literal + r"), (\d+), (" + rust_literal + r")\),$", line):
            page, base, words = rust_string(match[1]), int(match[2]), rust_string(match[3])
            assert page.encode()[base:base + 2] == b"\n\n"
            expected.extend((page.encode(), words.encode()))
            base_offsets.append(base)
        if match := re.search(r"=> Some\((" + rust_literal + r")\),$", line):
            expected.append(rust_string(match[1]).encode())
    actual = [data[int(start):int(end)] for start, end in re.findall(r"page\((\d+), (\d+)\)", lookup)]
    assert actual and actual == expected
    assert b"".join(actual) == data
    assert [int(base) for base in re.findall(r"=> \(page\(\d+, \d+\), (\d+), page\(", lookup)] == base_offsets
    assert re.sub(r"\bpub (fn|const)\b", r"\1", lookup).split("fn help_flag", 1)[1].split("fn operation_help", 1)[0] == baseline.split("fn help_flag", 1)[1].split("fn operation_help", 1)[0]
    languages = {row["explicit"][0].split("=")[1] for row in json.loads(fixture.read_bytes())}
    for language in languages:
        assert re.search(rf'"{language}" => \(page\(', lookup)
    print(f"{len(actual)} exact UTF-8 slices. Lookup {len(lookup.encode())} bytes; data {len(data)} bytes; prior Rust text {len(baseline.encode())} bytes.")
finally:
    shutil.rmtree(output)
