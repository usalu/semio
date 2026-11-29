"""📦 Capture a verified native compiler input on a short, dedicated build volume."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
workspace = Path.cwd().resolve()
volume = Path(sys.argv[1]).resolve(strict=True)
if not volume.is_mount() or volume == Path(volume.anchor) or workspace in volume.parents or volume in workspace.parents:
    raise RuntimeError("A distinct mounted compiler input volume is required")
owner = volume / ".procedural-compiler-owner"
if owner.exists():
    if owner.read_text() != str(generated): raise RuntimeError("Compiler input volume ownership mismatch")
else:
    if any(not p.name.startswith(".") for p in volume.iterdir()): raise RuntimeError("Compiler input volume is occupied")
    owner.write_text(str(generated))
roots = ["🧰️framework", "✏️s", "🌎️hub", "🎓️teaching", ".cargo", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "AGENTS.md", "package.json", "📋️project.json", "nx.json"]
def inventory():
    data = subprocess.check_output(["git","ls-files","-co","--exclude-standard","-z","--",*roots])
    entries = {os.fsdecode(path) for path in data.split(b"\0") if path}
    required = generated/"compiler-input-required-ignored.json"
    if required.exists():
        entries.update(json.loads(required.read_bytes()))
    return sorted(entries)

def identity(s):
    return (s.st_ino, s.st_mode, s.st_size, s.st_mtime_ns, s.st_ctime_ns)
manifest = {}
signatures = {}
for sweep in range(16):
    entries = inventory()
    active = set()
    changed = 0
    for path in entries:
        src, dst = workspace / path, volume / path
        if len(str(dst)) > 256: raise ValueError(f"Input path exceeds the length bound: {dst}")
        try: before = src.lstat()
        except FileNotFoundError: continue
        active.add(path)
        sig = identity(before)
        if signatures.get(path) == sig: continue
        if stat.S_ISLNK(before.st_mode):
            link = os.readlink(src)
            if os.path.isabs(link) or not (src.parent/link).resolve().is_relative_to(workspace):
                raise ValueError(f"External link in compiler inputs: {path}")
            data = os.fsencode(link)
            dst.parent.mkdir(exist_ok=True, parents=True)
            if dst.is_symlink() or dst.exists(): dst.unlink()
            dst.symlink_to(link, target_is_directory=src.is_dir())
            digest = hashlib.sha256(data).hexdigest()
        elif stat.S_ISREG(before.st_mode):
            dst.parent.mkdir(exist_ok=True, parents=True)
            h = hashlib.sha256()
            try:
                with src.open("rb") as source, dst.open("wb") as out:
                    for block in iter(lambda:source.read(1<<20),b""):
                        h.update(block)
                        out.write(block)
            except FileNotFoundError:
                continue
            os.chmod(dst, stat.S_IMODE(before.st_mode))
            os.utime(dst, ns=(before.st_mtime_ns,before.st_mtime_ns))
            digest = h.hexdigest()
        else:
            raise ValueError(f"Unsupported compiler input: {path}")
        try: after = src.lstat()
        except FileNotFoundError: continue
        if identity(after) != sig: continue
        signatures[path] = sig
        manifest[path] = digest
        changed += 1
    for path in set(signatures) - active:
        (volume/path).unlink(missing_ok=True)
        del signatures[path], manifest[path]
        changed += 1
    print("pass", sweep + 1, "files", len(signatures), "updated", changed, flush=True)
    if changed == 0 and len(signatures) == len(active): break
else:
    raise RuntimeError("Compiler inputs are still changing during capture")
with (generated/"compiler-input-sha256.json").open("w") as out:
    json.dump(manifest, out, ensure_ascii=False, separators=(",",":"))
print("captured", len(manifest), "verified source identities", flush=True)
