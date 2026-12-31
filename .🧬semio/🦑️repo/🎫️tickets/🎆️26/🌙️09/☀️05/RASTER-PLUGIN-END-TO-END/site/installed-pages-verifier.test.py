"""🧪️ Candidate-bound installed Pages checks on disposable tiny sites."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

SITE = Path(__file__).parent
GENERATED = SITE.parent / "🗑️generated"
CASES = json.loads((SITE / "installed-pages-cases.json").read_text())

def digest(data):
    return hashlib.sha256(data).hexdigest()

def build(root, frontend):
    files = {"index.html": frontend, "NOTICE.txt": b"source", "🔌️plugin-modules/🖨️raster/🧾️receipt.json": json.dumps({"pluginId":"raster","profile":"release","wasmSha256":"a" * 64}).encode(), "🔌️plugin-modules/🖨️raster/🧾️transpile.json": b'{"optimization":"applied"}'}
    rows = []
    for name, content in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
        rows.append({"path":name, "bytes":len(content), "sha256":digest(content)})
    (root / "CNAME").write_text("image.semio-tech.com\n")
    manifest = json.dumps({"version":1,"host":"image.semio-tech.com","files":rows}, ensure_ascii=False).encode()
    (root / ".static-site.json").write_bytes(manifest)
    return digest(manifest)

class CandidateTests(unittest.TestCase):
    def test_candidate(self):
        GENERATED.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=GENERATED) as folder:
            base = Path(folder)
            candidate = base / "candidate"; candidate.mkdir()
            expected = build(candidate, b"approved")
            for row in CASES:
                with self.subTest(row["name"]):
                    root = base / row["variant"]; root.mkdir()
                    build(root, b"other" if row["variant"] == "other" else b"approved")
                    if row["variant"] == "corrupt": (root / "index.html").write_bytes(b"tampered")
                    args = [] if row["variant"] == "baseline" else ["--candidate-manifest-sha256", expected]
                    result = subprocess.run(["repo","tools","exec","--light","python","--",str(SITE / "verify-installed-raster-pages.py"),str(root),*args],capture_output=True,text=True,env={**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_REPO_SELF_REINSTALL":"off"})
                    self.assertEqual(result.returncode == 0,row["ok"],result.stderr)
                    if row["ok"]: self.assertEqual(json.loads(result.stdout.strip().splitlines()[-1])["candidateBound"],row["variant"] != "baseline")
            for args in (["--candidate-manifest-sha256"], ["--candidate-manifest-sha256", "bad"]):
                result = subprocess.run(["repo","tools","exec","--light","python","--",str(SITE / "verify-installed-raster-pages.py"),str(candidate),*args],capture_output=True,env={**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_REPO_SELF_REINSTALL":"off"})
                self.assertNotEqual(result.returncode, 0)
            for variant in ("other", "corrupt"):
                result = subprocess.run(["repo","tools","exec","--light","python","--",str(SITE / "verify-installed-raster-pages.py"),str(base / variant),"--candidate-manifest-sha256",expected],capture_output=True,env={**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_REPO_SELF_REINSTALL":"off","PYTHONOPTIMIZE":"1"})
                self.assertNotEqual(result.returncode, 0)

if __name__ == "__main__": unittest.main()
