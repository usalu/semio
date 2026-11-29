"""🗄️ Reclaim superseded private BRep artifacts after the sealed compiler emits their replacements."""
import json
from pathlib import Path
import time

generated = Path(__file__).resolve().parent / "🗑️generated"
lane = (generated / "native-brep/build").resolve(strict=True)
source = Path.cwd().resolve()
sealed = Path("/Volumes/p3d-src")
evidence = json.loads((generated / "native-brep-module-diagnostic/🧾️native-compiler-evidence.json").read_text())
assert evidence["cores"] and (generated / "brep-mixed-single-worker.log").read_text().count("Authored installed result") == 9

def artifacts(log, root):
    units = {}
    for line in log.open():
        if not line.startswith('{"reason":"compiler-artifact"'):
            continue
        try:
            record = json.loads(line)
        except json.JSONDecodeError:
            continue
        manifest = Path(record["manifest_path"])
        if not manifest.is_relative_to(root) or ".cache" in manifest.parts:
            continue
        target = record["target"]
        key = (str(manifest.relative_to(root)), target["name"], tuple(target["kind"]), tuple(record["features"]), json.dumps(record["profile"], sort_keys=True))
        for name in record["filenames"]:
            path = Path(name)
            if path.suffix in {".rlib", ".rmeta"} and path.is_relative_to(lane):
                variant = (key, path.relative_to(lane).parts[0], path.suffix)
                units.setdefault(variant, set()).add(path)
    return units

old = artifacts(generated/"brep-mixed-final.log", source)
reclaimed = 0
seen = set()
while True:
    new = artifacts(generated/"brep-direct-warm.log", sealed)
    for key in old.keys() & new.keys():
        if len(old[key]) != 1 or len(new[key]) != 1:
            continue
        prior, = old[key]
        replacement, = new[key]
        if prior in seen or prior == replacement or not prior.is_file() or not replacement.is_file():
            continue
        if prior.is_symlink() or replacement.is_symlink() or prior.samefile(replacement):
            continue
        size = prior.stat().st_blocks * 512
        prior.unlink()
        reclaimed += size
        seen.add(prior)
    print(len(seen), reclaimed, flush=True)
    if (generated/"native-brep-module-current/🧾️native-compiler-evidence.json").exists():
        break
    time.sleep(45)
