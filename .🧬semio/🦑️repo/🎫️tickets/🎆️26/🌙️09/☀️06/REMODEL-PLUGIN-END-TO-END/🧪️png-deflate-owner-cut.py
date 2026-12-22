from pathlib import Path
from difflib import unified_diff
import sys
root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png")
old_key = "semio-s-artifact-stdio-deflate"
new_key = "semio-s-artifact-stdio-deflate-snapshot"
old_ident = "semio_s_artifact_stdio_deflate"
new_ident = "semio_s_artifact_stdio_deflate_snapshot"
old_row = old_key + " = { workspace = true }\n"
new_row = new_key + " = { workspace = true }\n"
manifest_files = [p for p in root.rglob("Cargo.toml") if old_row in p.read_text()]
source_files = [p for p in root.rglob("*.rs") if old_ident + "::" in p.read_text()]
assert len(manifest_files) == 10 and len(source_files) == 8
assert sum(p.read_text().count(old_ident + "::") for p in source_files) == 13
assert sum(p.read_text().count("::io::zlib_compress") for p in source_files) == 4
updates = {p: p.read_text().replace(old_row, new_row) for p in manifest_files}
workspace = root / "Cargo.toml"
old_block = "[workspace.dependencies." + old_key + "]\npath = \"../🗜️deflate/📦️packages/🦀️rust\"\n"
new_block = "[workspace.dependencies." + new_key + "]\npath = \"../🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust\"\n"
text = workspace.read_text()
assert text.count(old_block) == 1
updates[workspace] = text.replace(old_block, new_block)
for path in source_files:
    text = path.read_text().replace(old_ident + "::", new_ident + "::")
    text = text.replace(new_ident + "::{DeflateSnapshot, STDIO_DEFLATE_DOCUMENT_SCHEMA}", new_ident + "::{schema::snapshot::DeflateSnapshot, STDIO_DEFLATE_DOCUMENT_SCHEMA}")
    text = text.replace(new_ident + "::DeflateSnapshot", new_ident + "::schema::snapshot::DeflateSnapshot")
    text = text.replace("::io::zlib_compress", "::io::zlib::zlib_compress")
    assert old_ident + "::" not in text
    updates[path] = text
out = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/png-deflate-owner.patch")
diff = "".join("".join(unified_diff(p.read_text().splitlines(keepends=True), updated.splitlines(keepends=True), fromfile=str(p), tofile=str(p))) for p, updated in updates.items())
out.write_text(diff)
if sys.argv[1:] == ["--apply"]:
    for path, updated in updates.items():
        path.write_text(updated)
elif sys.argv[1:]:
    raise SystemExit("expected no arguments or --apply")
print("Prepared", len(updates), "files;", "applied" if sys.argv[1:] else "not applied", "->", out)
