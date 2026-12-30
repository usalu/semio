"""📦️ Prepares a component build input from the verified retained checkout and the reviewed replay-census move."""
from pathlib import Path
import ctypes
import hashlib
import json
import os
import shutil
import stat
import sys

source = Path(sys.argv[1]).resolve(strict=True)
destination = Path(sys.argv[2]).absolute()
digest = "bdc1dbcff86df889f5b96ecd1a77e660dfe1dd1b1cc97986a92fd5c30e26cde3"
if json.loads((source / ".snapshot.json").read_bytes())["digest"] != digest or destination.exists():
    raise SystemExit("use the exact retained cut and a new build-input directory")
if destination.parent != Path.home() / ".rb" or destination.name != "rc-bdc1":
    raise SystemExit("use the short native build cache destination")
store = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store")
engine = store / "⚙️engine/📥️lifted/🏪️store"
reader = store / "🔗️read"
engine_manifest = store / "⚙️engine/📦️packages/🦀️rust/Cargo.toml"
read_manifest = reader / "📦️packages/🦀️rust/Cargo.toml"
old_census = engine / "replay-census.rs"
new_census = reader / "🔬️replay-census/🦀️.rs"
original = (source / old_census).read_bytes()
fixture = json.loads(Path(__file__).with_name("🧫️replay-census-relocation.json").read_bytes())
if len(original) != fixture["originalBytes"] or hashlib.sha256(original).hexdigest() != fixture["originalSha256"]:
    raise SystemExit("retained replay census changed")

def replace_exact(body, old, new, count=1):
    if body.count(old) != count:
        raise ValueError(f"unsupported retained source spelling: {old}")
    return body.replace(old, new)

def updated(path, old, new):
    return replace_exact((source / path).read_text(encoding="utf-8"), old, new)

engine_code = updated(engine / "🦀️.rs", '#[path="replay-census.rs"]\npub mod replay_census;', "pub use semio_os_store_read::replay_census;")
engine_code = replace_exact(engine_code, "replay_census::before(owner,control)", "replay_census::before(owner,control.ledger_identity())")
reader_code = (source / (reader / "🦀️.rs")).read_text(encoding="utf-8").rstrip() + '\n\n#[cfg(feature = "replay-census")]\n#[path = "🔬️replay-census/🦀️.rs"]\npub mod replay_census;\n'
census = original.decode("utf-8")
census = replace_exact(census, "use super::*;", "use crate::ArtifactDerivedReplay;")
census = replace_exact(census, "pub(super) fn ", "pub fn ", 2)
census = replace_exact(census, "control:&semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>", "identity:NativeAllocationIdentity")
census = replace_exact(census, "control.ledger_identity()", "identity")
current = Path.cwd() / new_census
if not current.is_file() or current.read_bytes() != census.encode("utf-8"):
    raise SystemExit("the derived census is not identical to the reviewed live implementation")
read_manifest_text = (source / read_manifest).read_text(encoding="utf-8")
read_anchor = "[dependencies]"
if "[features]" in read_manifest_text:
    read_anchor = "[features]\n"
    read_manifest_text = replace_exact(read_manifest_text, read_anchor, read_anchor + "replay-census = []\n")
else:
    read_manifest_text = replace_exact(read_manifest_text, read_anchor, "[features]\nreplay-census = []\n\n" + read_anchor)
changes = {
    engine / "🦀️.rs": engine_code,
    engine_manifest: updated(engine_manifest, "replay-census = []", 'replay-census = ["semio-os-store-read/replay-census"]'),
    reader / "🦀️.rs": reader_code,
    read_manifest: read_manifest_text,
    new_census: census,
}

clone = ctypes.CDLL(None, use_errno=True).clonefile
clone.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int]
clone.restype = ctypes.c_int
def clone_file(old, new):
    if clone(os.fsencode(old), os.fsencode(new), 0):
        raise OSError(ctypes.get_errno(), "APFS clone failed", os.fspath(old))
    os.chmod(new, stat.S_IMODE(os.stat(new).st_mode) | stat.S_IWUSR)
    return new

def exclude(where, names):
    directory = Path(where)
    omitted = {"node_modules"} if "node_modules" in names and (directory / "node_modules").is_symlink() else set()
    if directory == source:
        omitted.update({".snapshot.json", ".snapshot.rows", ".git", ".cache"} & set(names))
    return omitted

temporary = destination.with_name(destination.name + ".pending")
if temporary.exists():
    raise SystemExit("the previous build-input preparation remains pending")
try:
    shutil.copytree(source, temporary, symlinks=True, copy_function=clone_file, ignore=exclude)
    for directory, _, _ in os.walk(temporary):
        os.chmod(directory, stat.S_IMODE(os.stat(directory).st_mode) | stat.S_IWUSR)
    for path, body in changes.items():
        target = temporary / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(body.encode("utf-8"))
    (temporary / old_census).unlink()
    temporary.rename(destination)
except Exception:
    if temporary.exists():
        shutil.rmtree(temporary)
    raise

print(json.dumps({
    "base": str(source), "baseDigest": digest, "buildInput": str(destination),
    "changed": {str(path): hashlib.sha256(text.encode("utf-8")).hexdigest() for path, text in changes.items()},
    "removed": [str(old_census)],
}, ensure_ascii=False))
