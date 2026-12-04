"""🧪️ Retain exact development extension bytes for diagnostic-only browser capture."""
import hashlib
import json
from pathlib import Path
import re
import shutil
import sys
import tempfile

MARKER = "🧾️diagnostic-provider.json"
LOCATION = Path(".cache/b/p/m/browser/prototype/runtime/react/generation3d/extensions")


def sha256(path):
    if not path.is_file() or path.is_symlink():
        raise ValueError(f"Expected a regular diagnostic package file at {path}")
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def stage_providers(workspace, ticket, output):
    pins = json.loads((ticket / "🧫️diagnostic-provider-pins.json").read_text())
    output.mkdir(parents=True, exist_ok=True)
    for slug, package in pins.items():
        name, files = package["directory"], package["sha256"]
        owner = f"flow-extension-{slug}"
        if slug not in ("brep", "math") or any("/" in item or "\\" in item or item.startswith(".") for item in [name, *files]):
            raise ValueError("Invalid diagnostic provider inventory")
        source, target = workspace / LOCATION / name, output / slug
        expected = {"version": 1, "extensionId": owner, "files": sorted(files)}
        if not target.exists():
            with tempfile.TemporaryDirectory(prefix=slug + "-", dir=output) as temporary:
                stage = Path(temporary) / "module"
                stage.mkdir()
                for file, digest in files.items():
                    candidate = source / file
                    if candidate.is_symlink() or not candidate.is_file():
                        raise ValueError(f"Invalid diagnostic provider file {candidate}")
                    shutil.copyfile(candidate, stage / file)
                    if sha256(stage / file) != digest:
                        raise ValueError(f"Diagnostic provider bytes differ from the pin: {candidate}")
                (stage / MARKER).write_text(json.dumps(expected, ensure_ascii=False) + "\n")
                stage.rename(target)
        if json.loads((target / MARKER).read_text()) != expected:
            raise ValueError(f"Diagnostic provider roster changed: {target}")
        for file, digest in files.items():
            if sha256(target / file) != digest:
                raise ValueError(f"Diagnostic provider snapshot changed: {target / file}")
    return {slug: output / slug for slug in pins}


if __name__ == "__main__":
    label, = sys.argv[1:]
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,31}", label):
        raise ValueError("Expected a unique lowercase diagnostic label")
    ticket = Path(__file__).resolve().parent
    print({slug: str(path) for slug, path in stage_providers(Path.cwd(), ticket, ticket / "🗑️generated/dec03-wire" / f"providers-{label}").items()})
