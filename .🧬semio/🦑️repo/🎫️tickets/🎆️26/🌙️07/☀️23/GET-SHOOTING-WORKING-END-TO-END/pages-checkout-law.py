import hashlib
import json
from pathlib import Path
import runpy
import subprocess
import tempfile

TICKET = Path(__file__).resolve().parent
MANIFEST = ".semio-site.json"
VECTORS = json.loads((TICKET / "pages-checkout-vectors.json").read_text())
verify_release = runpy.run_path(str(TICKET / "pages-check.py"))["verify_release"]

ORACLE = """
import glob from "fast-glob";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
const [output, vectors, receiptPath] = process.argv.slice(1);
const fixture = JSON.parse(readFileSync(vectors, "utf8"));
const accepted = JSON.parse(readFileSync(receiptPath, "utf8"));
const paths = accepted.files.map(x => x.path);
for (const row of fixture.cases) {
  const cwd = join(output, row.name);
  const files = new Set(glob.sync("**/*", {cwd, dot: true, ignore: [".git/**", "CNAME", "README.md", ".semio-site.json"]}));
  const missing = paths.filter(path => !files.has(path)).sort();
  const unexpected = [...files].filter(path => !paths.includes(path)).sort();
  const local = JSON.parse(readFileSync(join(cwd, ".semio-site.json"), "utf8"));
  const correctDomain = readFileSync(join(cwd, "CNAME"), "utf8").trim() === "3d-to-2d.semio-tech.com";
  const error = !isDeepStrictEqual(local, accepted) ? "receipt differs" : !correctDomain ? "CNAME differs" : [...missing, ...unexpected].join(", ");
  console.log(JSON.stringify({name: row.name, missing, unexpected, error}));
}
"""


def write_files(root, files):
    for relative, value in files.items():
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(value, encoding="utf-8", newline="\n")


def main():
    output = TICKET / "🗑️generated"
    output.mkdir(exist_ok=True)
    records = [
        {"path": path, "bytes": len(value.encode()), "sha256": hashlib.sha256(value.encode()).hexdigest()}
        for path, value in VECTORS["owned"].items()
    ]
    clean_receipt = {"version": 1, "files": records}
    with tempfile.TemporaryDirectory(prefix="pages-checkout-", dir=output) as temp:
        root = Path(temp)
        receipt_path = root / MANIFEST
        receipt_path.write_text(json.dumps(clean_receipt))
        expected = []
        for row in VECTORS["cases"]:
            checkout = root / row["name"]
            write_files(checkout, VECTORS["owned"] | VECTORS["unmanaged"] | row["writes"])
            for name in row["removes"]:
                (checkout / name).unlink()
            (checkout / MANIFEST).write_text(json.dumps({
                "version": 1,
                "files": [record for record in records if record["path"] not in row["receiptOmits"]],
            }))
            try:
                facts = verify_release(checkout, receipt_path, exact_checkout=True)
            except ValueError as fault:
                assert row["error"] and row["error"] in str(fault), (row["name"], str(fault))
            else:
                assert not row["error"], row["name"]
                assert facts["files"] == len(records), facts
            expected.append({key: row[key] for key in ("name", "missing", "unexpected", "error")})
        command = ["repo", "tools", "exec", "--light", "bun", "--", "-e", ORACLE, "--", str(root), str(TICKET / "pages-checkout-vectors.json"), str(receipt_path)]
        oracle = subprocess.run(command, capture_output=True, text=True, check=True, timeout=30)
        rows = [json.loads(line) for line in oracle.stdout.splitlines() if line.startswith("{")]
        assert rows == expected, (rows, expected)
        print(f"{len(expected)} Pages checkout cases passed with the independent fast-glob inventory")


if __name__ == "__main__":
    main()
