"""🔁️ Bundles the site until no export is missing: a module that lacks an export its importer needs is taken from live together with its folder, because the copy then holds an older version than the importer. Stops at any other failure. Usage (repo root): python3 -I <this file> <copy>"""
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

def source_folder(copy, base, module, importer, resolve_relative):
    """🧭️ Resolve a bundler diagnostic to a relative folder within the frozen source tree."""
    root = Path(copy).resolve()
    entry = Path(base)
    origin = (entry / importer).parent if resolve_relative and module.startswith(".") else entry
    folder = (origin / module).resolve().parent
    if folder == root or not folder.is_relative_to(root):
        return None
    return os.fspath(folder.relative_to(root))


def install_native_descriptor(copy, module, expected_core):
    """🔏️ Projects the exact published Shooting descriptor into the frozen catalog source."""
    core = module / "semio_hub_shooting_component.core.wasm"
    if module.name != "🎥️shooting" or core.is_symlink():
        raise ValueError("Expected the published Shooting component")
    digest = hashlib.sha256()
    with core.open("rb") as binary:
        for chunk in iter(lambda: binary.read(1 << 20), b""):
            digest.update(chunk)
    if digest.hexdigest() != expected_core:
        raise ValueError("Published Shooting core changed before catalog generation")
    receipt = module.parent / ".r" / module.name / "receipt.json"
    files = json.loads(receipt.read_bytes())["files"]
    directory = copy / "🌎️hub/🧩️compositions/🎥️shooting/🧩️component"
    names = ("🔣️.json", "🛂️.descriptor.semio")
    bodies = {}
    for name in names:
        source = module / name
        entries = [row for row in files if row["path"] == name]
        if len(entries) != 1 or source.is_symlink():
            raise ValueError(f"Expected one physical Shooting descriptor entry for {name}")
        data = source.read_bytes()
        if len(data) != entries[0]["bytes"] or hashlib.sha256(data).hexdigest() != entries[0]["sha256"]:
            raise ValueError(f"The published Shooting descriptor changed for {name}")
        bodies[name] = data
    directory.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=directory) as staging:
        scratch = Path(staging)
        for name, body in bodies.items():
            (scratch / name).write_bytes(body)
        for name in names:
            (scratch / name).replace(directory / name)



def main():
    copy, ticket = os.path.abspath(sys.argv[1]), os.path.dirname(os.path.abspath(__file__))
    source_root = Path(os.environ.get("SEMIO_SITE_SOURCE_ROOT", os.getcwd())).resolve(strict=True)
    native = os.environ.get("SEMIO_SITE_NATIVE_MODULE")
    digest = os.environ.get("SEMIO_SITE_NATIVE_CORE_SHA256")
    if bool(native) != bool(digest):
        raise ValueError("A published browser module and its core digest are both required")
    if native:
        install_native_descriptor(Path(copy), Path(native), digest)
    base = os.path.join(copy, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev")
    log = os.path.join(ticket, "🗑️generated/site-bundle.log")
    done = set()
    while True:
        with open(log, "wb") as out:
            code = subprocess.call(["sh", os.path.join(ticket, "site-bundle.sh"), "release"], stdout=out, stderr=subprocess.STDOUT)
        if code == 0:
            sys.exit(print("bundled"))
        text = open(log, encoding="utf8", errors="ignore").read()
        found = re.search(r'"(\w+)" is not exported by "([^"]+)", imported by "([^"]+)"', text) or re.search(r"Could not (load|resolve) \"?([^\s\"]+)\"?[^\n]*from \"([^\"]+)\"", text)
        tool = re.search(r"Export named '(\w+)' not found in module '([^']+)'", text)
        if not found and not tool:
            if "Terminated: 15" in text or "Killed: 9" in text:
                sys.exit("the bundler was killed: run this inside `repo capacity run --memory=1500 --cpu=4 --`")
            print("\n".join(line[:300] for line in text.split("\n") if re.search(r"rror|✗|exceed", line))[:1500])
            sys.exit(code)
        name, module, importer = found.groups() if found else (*tool.groups(), "a build tool")
        folder = source_folder(copy, base, module, importer, name in ("resolve", "load"))
        if folder is None:
            sys.exit(f"source folder is outside the frozen repository: {module}, for {importer}")
        if folder in done:
            sys.exit(f"still missing after sync: {name} in {module}, for {importer}")
        done.add(folder)
        taken = 0
        for source, folders, files in os.walk(source_root / folder):
            folders[:] = [entry for entry in folders if entry not in ("node_modules", "target", "🗑️generated", "🤖️generated", "🧪️tests")]
            for entry in files:
                if entry.endswith((".ts", ".tsx", ".json", ".css", ".mjs")):
                    relative = Path(source).relative_to(source_root)
                    target = os.path.join(copy, relative, entry)
                    data = (Path(source) / entry).read_bytes()
                    if not os.path.exists(target) or open(target, "rb").read() != data:
                        os.makedirs(os.path.dirname(target), exist_ok=True)
                        if os.path.lexists(target):
                            os.remove(target)
                        open(target, "wb").write(data)
                        taken += 1
        print(f"{name}: {taken} files of {folder[-70:]}", flush=True)


if __name__ == "__main__":
    main()
