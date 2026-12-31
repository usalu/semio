"""🧪 Verifies the CAD handoff without invoking the real publisher."""
from hashlib import sha256
import json
from pathlib import Path
import runpy
import sqlite3
from tempfile import TemporaryDirectory

here = Path(__file__).parent
promotion = runpy.run_path(str(here / "promote-qualified-cad.py"))
schema = json.loads((here / "cad-qualification.schema.json").read_text())
fixture = json.loads((here / "fixtures/cad-qualification-cases.json").read_text())
generated = here.parent / "🗑️generated"
generated.mkdir(exist_ok=True)
gates = schema["properties"]["gates"]["const"]
packed = b'{"version":1,"host":"cad.semio-tech.com","release":"0123456789ab"}\n'
native_bytes = b'{"version":1,"components":[]}\n'
native_sha = sha256(native_bytes).hexdigest()
candidates = dict(nativeRosterSha256=native_sha, release="0123456789ab", indexSha256="a"*64, browserManifestSha256="b"*64,
                  core={"sha256":"c"*64})

with sqlite3.connect(":memory:") as sql, TemporaryDirectory(dir=generated, prefix="cad-q-") as tmp:
    root = Path(tmp)
    stage, raw, target = (root / name for name in ("stage", "raw", "site"))
    for directory in (stage, raw, target):
        directory.mkdir()
    qualification = root / "receipt.json"
    native = root / "native.json"
    publisher_calls = []
    def publisher(command, *, check):
        passed = Path(command[command.index("--verified-preview") + 1])
        assert passed.read_bytes() == packed
        assert command[0] == "repo" and command[2:4] == ["static-site", "cad"]
        assert "--dry-run" in command
        publisher_calls.append(passed)
    for row in fixture:
        if row.get("failedGate") or row.get("postVerified") is False or row.get("production") is False:
            continue
        roster = list(gates)
        if row.get("dropLast"):
            roster.pop()
        if dropped := row.get("dropGate"):
            roster.remove(dropped)
        if row.get("duplicateLast"):
            roster[-1] = roster[-2]
        if replacement := row.get("replaceLast"):
            roster[-1] = replacement
        compared, = sql.execute("SELECT json(?) = json(?)", (json.dumps(roster), json.dumps(gates))).fetchone()
        assert bool(compared) == (not any(key in row for key in ("dropLast", "dropGate", "duplicateLast", "replaceLast")))
        native.write_bytes(native_bytes + (b" " if row.get("mutateNativeRoster") else b""))
        evidence = dict(version=row.get("version", schema["properties"]["version"]["const"]), host="cad.semio-tech.com",
            release=candidates["release"], coreSha256=candidates["core"]["sha256"], gates=roster,
            indexSha256=candidates["indexSha256"], manifestSha256=candidates["browserManifestSha256"],
            packedReceiptSha256=sha256(packed).hexdigest(), nativeRosterSha256=native_sha)
        if row.get("noNativeRoster"):
            evidence.pop("nativeRosterSha256")
        qualification.write_text(json.dumps(evidence))
        if row.get("duplicateField"):
            qualification.write_text(qualification.read_text()[:-1] + ', "version": 1}')
        stage_receipt = stage / ".static-site.json"
        stage_receipt.write_bytes(packed + (b" " if row.get("mutatePacked") else b""))
        def verify(stage_arg, source, *, require_extensions, roster_data):
            assert roster_data == native_bytes
            assert stage_arg == stage and source is None and require_extensions
            if row.get("changeDuringVerify"):
                stage_receipt.write_bytes(packed + b" ")
            return {**candidates, "core":{"sha256":"d"*64}} if row.get("mutateCore") else candidates
        try:
            promotion["promote"](qualification, stage, raw, target, None, "001122334455", True,
                                 native_roster=native, publisher=publisher, verify=verify)
        except ValueError:
            assert not row["accepted"], row
        else:
            assert row["accepted"], row
    assert len(publisher_calls) == 1 and not publisher_calls[0].exists()
print("CAD receipt and guarded promotion match the independent SQLite roster reference.")
