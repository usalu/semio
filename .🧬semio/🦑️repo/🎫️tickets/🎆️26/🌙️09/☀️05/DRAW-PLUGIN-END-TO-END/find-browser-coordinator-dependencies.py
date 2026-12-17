"""🔗 Identify exact coordinator files needed by merged browser framework entry points."""

from pathlib import Path
from hashlib import sha256
from zipfile import ZIP_DEFLATED, ZipFile
import ast
import json
import sys


class Scope:
    def __contains__(self, path):
        return (
            path.startswith("🧰️framework/🛍️products/💻️os/🔨️modules/")
            and path.endswith(".rs")
            and any(prefix in path for prefix in (
                "🗄️document-archive-load/", "💧️hydration/", "📥️staging/🪜️maintenance-ladder/",
            ))
        )


snapshot, output = map(Path, sys.argv[1:])
parser = Path(__file__).with_name("compare-native-coordinator-cut.py")
tree = ast.parse(parser.read_text())
definitions = ast.Import, ast.ImportFrom, ast.FunctionDef, ast.ClassDef
tree.body = [node for node in tree.body if isinstance(node, definitions)]
helpers = {}
exec(compile(tree, str(parser), "exec"), helpers)
hlc, count, _, entries = helpers["snapshot_entries"](snapshot, Scope())
report = {}
store = snapshot.parents[2] / "blobs"
symbols = [b"from_verified_pack", b"note_hydration_work", b"require_current_document", b"interaction_settled"]
seen = set()
with ZipFile(output, "x", ZIP_DEFLATED) as archive:
    for path, entry in entries.items():
        if entry["operation"] != "put":
            continue
        digest = entry["sha256"]
        raw = (store / digest[:2] / digest).read_bytes()
        assert sha256(raw).hexdigest() == digest and len(raw) == entry["bytes"]
        found = [symbol.decode() for symbol in symbols if symbol in raw]
        if not found:
            continue
        local = Path(path)
        local_digest = sha256(local.read_bytes()).hexdigest() if local.is_file() else None
        report[path] = {"sha256": digest, "localSha256": local_digest, "hlc": entry["hlc"], "symbols": found}
        if digest not in seen:
            archive.writestr(digest, raw)
            seen.add(digest)
    archive.writestr("manifest.json", json.dumps({"snapshot": hlc, "entries": report}, ensure_ascii=False))
print(json.dumps(report, ensure_ascii=False))
