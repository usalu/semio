import json
from hashlib import sha256
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory

ticket = Path(__file__).parent
fixture = json.loads((ticket / "🧪️release-source-cut.json").read_bytes())
verify = runpy.run_path(str(ticket / "🐍️verify-next-block-release.py"))["verify_guest_source_cut"]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
for case in fixture["cases"]:
    with TemporaryDirectory(prefix="block-source-cut-", dir=generated) as scratch:
        workspace = Path(scratch)
        required = tuple(Path(name) for name, _ in fixture["files"])
        for name, text in fixture["files"]:
            path = workspace / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(text.encode())
        if case.get("edit"):
            (workspace / case["edit"]).write_bytes(b"new picker\n")
        if case.get("drop"):
            (workspace / case["drop"]).unlink()
        rows = [list(row) for row in fixture["rows"]]
        digest = fixture["sourceTreeDigest"]
        if case.get("tamper"):
            rows[0][1] = "0" * 64
        if case.get("duplicate"):
            rows.append(rows[0])
        if case.get("unknown"):
            next(row for row in rows if row[0] == case["unknown"])[1] = None
        if case.get("duplicate") or case.get("unknown"):
            digest = sha256(json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()
        provenance = workspace / "sources.json"
        provenance.write_text(json.dumps({"schema": "semio.plugin.component-sources/v1", "sourceTreeDigest": digest, "rows": rows}, ensure_ascii=False), encoding="utf-8")
        try:
            verify(provenance, digest, workspace, required)
        except ValueError as error:
            assert case["expected"] and case["expected"] in str(error), (case["name"], str(error))
        else:
            assert case["expected"] is None, case["name"]
        print(case["name"])
