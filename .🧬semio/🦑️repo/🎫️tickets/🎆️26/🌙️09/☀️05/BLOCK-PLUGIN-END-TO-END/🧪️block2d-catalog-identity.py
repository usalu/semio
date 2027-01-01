"""🔑️ Compare the actual Rust catalogue row expression with an independent identity oracle."""

from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

ticket = Path(__file__).parent
fixture = json.loads((ticket / "🧪️block2d-catalog-identity.json").read_bytes())
workspace = Path.cwd()
editor = next(workspace.glob("✏️s/**/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🛍️catalogue/🦀️.rs")).parents[2]
panel = editor / "📌️panels/🛍️catalogue/🦀️.rs"
interaction = editor / "🕹️interaction/🦀️.rs"
hasher = workspace / "🧰️framework/🔨️modules/🔏️hash/🦀️.rs"
text = panel.read_text()
row = text[text.index("fn kind_catalog_item("):]
expression = row[row.index("    let id ="):row.index("    let label =")]
production = ""
if "puzzle2d_catalog_handle_row_key" in expression:
    source = interaction.read_text()
    start = source.index("pub fn puzzle2d_catalog_handle_row_key(")
    fn = source[start:source.index("\n}", start)+2]
    sha = hasher.read_text()
    stop = sha.index("\n}", sha.index("pub fn hex_lower(")) + 2
    production = "mod semio_framework_hash {\n" + sha[:stop] + "\n}\n" + fn
runner = """
fn main() {
    let mut args = std::env::args().skip(1);
    let slice = "handles";
    let section_id = args.next().unwrap();
    let kind_id = args.next().unwrap();
    let owner = args.next();
    let catalog_id = owner.as_deref();
    EXPRESSION
    println!("{id}");
}
""".replace("EXPRESSION", expression)

def oracle(owner: str | None, kind: str) -> str:
    name = owner.encode() if owner is not None else b""
    record = (b"\x00" if owner is None else b"\x01") + len(name).to_bytes(8, "little") + name + kind.encode()
    return fixture["section"] + "." + sha256(record).hexdigest()

cases = [
    (fixture["first"]["owner"], fixture["sharedHandle"]),
    (fixture["second"]["owner"], fixture["sharedHandle"]),
    *[(row["owner"] if row["owner"] is None else row["owner"] * row.get("repeat", 1), row["kind"] * row.get("kindRepeat", 1)) for row in fixture["extra"]],
]

if "--source-only" in sys.argv:
    if 'format!("{section_id}.{kind_id}")' in expression and "puzzle2d_catalog_handle_row_key" not in expression:
        legacy = [fixture["section"] + "." + kind for _, kind in cases]
        assert len(set(legacy)) == len(cases), "catalogues with the same local handle ID collide"
    assert "puzzle2d_catalog_handle_row_key(catalog_id, kind_id)" in expression
    assert all(term in production for term in [
        "catalog_id.is_some()", "owner.len() as u64", "owner.as_bytes()", "kind_id.as_bytes()", ".to_le_bytes()",
    ])
    independent = [oracle(owner, kind) for owner, kind in cases]
    assert len(set(independent)) == len(cases) and max(map(len, independent)) < 100
    print(f"{len(cases)} independent keys and the production renderer wiring pass")
    raise SystemExit(0)

generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="catalog-row-", dir=generated) as scratch:
    root = Path(scratch)
    source, binary = root / "probe.rs", root / "probe"
    source.write_text(production + runner, encoding="utf-8")
    subprocess.run(["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc", "--edition=2024", "-Awarnings", str(source), "-o", str(binary)], check=True)
    observed = [subprocess.check_output([str(binary), fixture["section"], kind, *([] if owner is None else [owner])], text=True).strip() for owner, kind in cases]
    assert len(set(observed)) == len(cases), observed
    assert observed == [oracle(owner, kind) for owner, kind in cases], observed
    assert max(map(len, observed)) < 100
    print(f"{len(cases)} Rust catalogue row keys match the independent SHA-256 oracle")
