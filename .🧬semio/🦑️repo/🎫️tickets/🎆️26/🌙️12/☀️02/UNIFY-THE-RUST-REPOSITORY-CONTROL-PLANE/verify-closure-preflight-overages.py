"""🧾 Check aggregate rejection without altering the sealed source or real compiler evidence."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

ticket = Path(__file__).parent
root = Path(sys.argv[1]).resolve(strict=True)
previous = Path(sys.argv[2]).resolve(strict=True)
fixture = json.loads((ticket / "closure-preflight-overages.json").read_text())
assert fixture["version"] == 1
original = json.loads((previous / "generated.json").read_text())
baseline = json.loads((previous / "audit.json").read_text())
staged = ticket / "🗑️generated"
repo = os.environ.get("SEMIO_TOOL_REPO") or "repo"

with TemporaryDirectory(prefix="preflight-overages-", dir=staged) as temporary:
    location = Path(temporary)
    outputs = {}
    increased = {}
    for row in fixture["outputs"]:
        package, name, size = row["package"], row["name"], row["insert"]
        folder = location / package
        shutil.copytree(original[package], folder)
        outputs[package] = str(folder)
        increased[package] = size
        payload = b" " * size
        if row["encoding"] == "rust-comment":
            payload = b"/*" + payload[4:] + b"*/"
        else:
            assert row["encoding"] == "spaces"
        with (folder / name).open("ab") as stream:
            stream.write(payload)
    record = location / "generated.json"
    record.write_text(json.dumps(outputs))
    def audit():
        result = subprocess.run([repo, "tools", "exec", "--light", "bun", "--",
                                 ticket / "audit-native-source-envelope.mjs", previous / "plan.json",
                                 root, "linux", "aarch64", "--project-ui", previous / "cfg.json", record],
                                cwd=ticket.parents[6], stdout=subprocess.PIPE, check=True, timeout=60)
        return json.loads(result.stdout)

    actual = audit()
    link = fixture["refusedLink"]
    substituted = Path(outputs[link["package"]]) / link["name"]
    substituted.unlink()
    substituted.symlink_to(link["target"])
    assert substituted.is_symlink() and not substituted.exists()
    refused = [row for row in audit() if row.get("error")]
    assert len(refused) == 1 and refused[0]["name"] == link["package"].replace("-", "_")
    assert "One regular compiler Source file required" in refused[0]["error"]

failures = {}
for row, original_row in zip(actual, baseline, strict=True):
    assert all(row[field] == original_row[field] for field in ("packageName", "name", "entry"))
    package = row["packageName"]
    assert not row.get("error") and not row["missingGenerated"]
    if not row["generated"] or package not in increased:
        assert row["observed"] == original_row["observed"] and row["excess"] == []
        continue
    observed = original_row["observed"]["bytes"] + increased[package]
    assert row["observed"]["bytes"] == observed > row["limits"]["maxSourceBytes"]
    assert row["excess"] == fixture["dimensions"]
    failures[package] = observed
assert set(failures) == set(increased)
print(json.dumps({"units": len(actual), "simultaneousByteOverages": failures, "refusedGeneratedLink": True}))
