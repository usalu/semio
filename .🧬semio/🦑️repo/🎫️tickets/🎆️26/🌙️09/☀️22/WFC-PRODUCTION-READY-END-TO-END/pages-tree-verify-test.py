"""🧪️ Exact published tree verification fixtures."""
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location("pages_verify", HERE / "pages-tree-verify.py")
verify = importlib.util.module_from_spec(spec)
spec.loader.exec_module(verify)

class PublishedTreeTest(unittest.TestCase):
    def test_neutral_cases(self):
        vectors = json.loads((HERE / "pages-tree-cases.json").read_text())
        scratch = HERE / "🗑️generated"
        scratch.mkdir(exist_ok=True)
        for case in vectors["cases"]:
            with self.subTest(case=case["name"]), tempfile.TemporaryDirectory(dir=scratch) as root:
                candidate, target = Path(root) / "candidate", Path(root) / "target"
                candidate.mkdir(); target.mkdir(); (target / ".git").mkdir()
                entries = {}
                for name in ["index.html", "404.html", ".nojekyll", *[x + "/index.html" for x in ("bitmap", "grid2d", "wfc2d", "grid3d", "wfc3d")]]:
                    data = ("fixture:" + name).encode(); entries[name] = data
                    for tree in (candidate, target):
                        dest = tree / name; dest.parent.mkdir(parents=True, exist_ok=True); dest.write_bytes(data)
                receipt = json.dumps({"version":1,"files":[{"path":k,"bytes":len(v),"sha256":hashlib.sha256(v).hexdigest()} for k,v in sorted(entries.items())]}).encode()
                for tree in (candidate, target): (tree / ".semio-site.json").write_bytes(receipt)
                (target / "CNAME").write_bytes(b"wfc.semio-tech.com")
                (target / "README.md").write_bytes(b"readme")
                domain = hashlib.sha256((target / "CNAME").read_bytes()).hexdigest()
                readme = hashlib.sha256((target / "README.md").read_bytes()).hexdigest()
                pin = hashlib.sha256(receipt).hexdigest(); change = case["change"]
                if change == "candidate-byte": (candidate / "index.html").write_bytes(b"wrong")
                if change == "installed-byte": (target / "index.html").write_bytes(b"wrong")
                if change == "extra": (target / "other.txt").write_bytes(b"extra")
                if change == "empty-dir": (target / "unexpected").mkdir()
                if change == "symlink":
                    try: (target / "alias").symlink_to("index.html")
                    except (OSError, NotImplementedError): continue
                if change == "cname": (target / "CNAME").write_bytes(b"other.example")
                if change == "readme": (target / "README.md").write_bytes(b"changed")
                if change == "receipt": (target / ".semio-site.json").write_bytes(receipt + b" ")
                if change == "pin": pin = "0" * 64
                if change == "candidate-extra": (candidate / "unlisted").write_bytes(b"extra")
                if change == "missing": (target / "index.html").unlink()
                if change in ("traversal", "duplicate", "versioned"):
                    altered = json.loads(receipt)
                    if change == "traversal": altered["files"][0]["path"] = "../outside"
                    if change == "duplicate": altered["files"].append(altered["files"][0])
                    if change == "versioned": altered["assetReleases"] = ["0123456789ab"]
                    receipt = json.dumps(altered).encode()
                    pin = hashlib.sha256(receipt).hexdigest()
                    for tree in (candidate, target): (tree / ".semio-site.json").write_bytes(receipt)
                if case["valid"]:
                    verify.verify(candidate, target, pin, domain, readme)
                    node = r"""const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),Ajv=require('ajv');const roots=process.argv.slice(1),m=JSON.parse(fs.readFileSync(path.join(roots[0],'.semio-site.json')));const schema={type:'object',required:['version','files'],additionalProperties:false,properties:{version:{const:1},files:{type:'array',items:{type:'object',required:['path','bytes','sha256'],additionalProperties:false,properties:{path:{type:'string'},bytes:{type:'integer',minimum:0},sha256:{type:'string',pattern:'^[0-9a-f]{64}$'}}}}}};if(!new Ajv().validate(schema,m))process.exit(2);for(const root of roots)for(const e of m.files){const b=fs.readFileSync(path.join(root,e.path));if(b.length!==e.bytes||crypto.createHash('sha256').update(b).digest('hex')!==e.sha256)process.exit(3)}"""
                    oracle = subprocess.run(["repo", "tools", "exec", "--light", "node", "--", "-e", node, str(candidate), str(target)], capture_output=True, text=True)
                    self.assertEqual(oracle.returncode, 0, oracle.stderr)
                    cli = ["repo", "tools", "exec", "--light", "python", "--", str(HERE / "pages-tree-verify.py"), "--candidate", str(candidate), "--checkout", str(target), "--receipt-sha256", pin, "--cname-sha256", domain, "--readme-sha256", readme]
                    result = subprocess.run(cli, capture_output=True, text=True)
                    self.assertEqual(result.returncode, 0, result.stderr)
                    (target / "unexpected.txt").write_text("extra")
                    result = subprocess.run(cli, capture_output=True, text=True)
                    self.assertNotEqual(result.returncode, 0)
                else:
                    with self.assertRaises((ValueError, OSError)): verify.verify(candidate, target, pin, domain, readme)

if __name__ == "__main__": unittest.main()
