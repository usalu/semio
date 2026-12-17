"""📏️ Check the XLSX Wasip2 source closures with the repository's crate budgets."""

import json
from pathlib import Path
import subprocess
import tomllib


def main():
    """🔎️ Measures every authored XLSX library with the pinned Rust target configuration."""
    root = next(parent for parent in Path(__file__).resolve().parents if (parent / "🧰️framework").is_dir())
    xlsx = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
    crates = []
    for manifest in sorted(xlsx.rglob("Cargo.toml")):
        data = tomllib.loads(manifest.read_text(encoding="utf-8"))
        name = data.get("package", {}).get("name", "")
        entry = data.get("lib", {}).get("path")
        if entry and name.startswith("semio-s-artifact-stdio-xlsx") and "🧪️tests" not in manifest.parts:
            crates.append([name, str((manifest.parent / entry).resolve()), str(manifest.parent)])
    xml = xlsx.parent / "📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot"
    for manifest in sorted(xml.rglob("Cargo.toml")):
        data = tomllib.loads(manifest.read_text(encoding="utf-8"))
        entry = data.get("lib", {}).get("path")
        if entry:
            crates.append([data["package"]["name"], str((manifest.parent / entry).resolve()), str(manifest.parent)])
    if not crates:
        raise SystemExit("No XLSX library manifests found")
    target = subprocess.run(["rustc", "--print", "cfg", "--target", "wasm32-wasip2"], cwd=root, check=True, text=True, capture_output=True)
    cfg = [line.replace('="', '=').removesuffix('"') for line in target.stdout.splitlines()] + ["debug_assertions"]
    script = """
import { measureRustCrate, measureFits } from './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️authoring/📦️crate-tree/🗺️plan/📏️measure/🟦️.ts';
import { CRATE_HARD_BUDGET, CRATE_TARGET_BUDGET } from './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️authoring/📦️crate-tree/🗺️plan/💰️budget/🟦️.ts';
const [inputs, cfg] = process.argv.slice(1).map(value => JSON.parse(value));
let exceeded = 0;
for (const [name, source, directory] of inputs) {
  const measure = await measureRustCrate(process.cwd(), source, false, new Map(), directory, cfg);
  const fits = measureFits(measure, CRATE_HARD_BUDGET);
  if (!measureFits(measure, CRATE_TARGET_BUDGET)) {
    console.log(name, measure.files, measure.bytes, measure.lines, fits ? '' : 'EXCEEDS');
  }
  exceeded += Number(!fits);
}
console.log(`Checked ${inputs.length} XLSX and XML snapshot libraries, ${exceeded} over budget`);
process.exitCode = Number(exceeded > 0);
"""
    return subprocess.run(
        ["repo", "tools", "exec", "--light", "bun", "--", "-e", script,
         json.dumps(crates, ensure_ascii=False), json.dumps(cfg)], cwd=root, check=False,
    ).returncode


if __name__ == "__main__":
    raise SystemExit(main())
