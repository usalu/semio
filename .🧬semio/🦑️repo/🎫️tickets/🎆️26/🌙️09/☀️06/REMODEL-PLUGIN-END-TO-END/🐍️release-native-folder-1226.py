"""📦 Replays reviewed folder authority and GLB changes on the pinned browser runtime."""

import sys
from pathlib import Path


live, pinned = map(Path, sys.argv[1:])
modules = Path("🧰️framework/🛍️products/💻️os/🔨️modules")
folder = modules / "🔌️plugin/⚛️reactor/🚪️lifetime/📥️folder-load.rs"
archive = modules / "📡️spr/🧵️channel/📦️archive/🛬️ingress"
ingress = archive / "🦀️.rs"
receipt = archive / "🧾️receipt/🦀️.rs"
mesh = Path("🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/💾️binary/🧊️stream/🦀️.rs")

folder_after = (live / folder).read_text()
assert folder_after.count("const ARCHIVE_BYTES: usize = 8 * 1024 * 1024;") == 1
assert folder_after.count("spr_bytes: ARCHIVE_BYTES") == 1
authority_start = folder_after.index("/// 📐️ A folder reopens")
authority_end = folder_after.index("};", folder_after.index("const LIMITS:")) + 2
legacy_authority = """const LIMITS: DocumentArchiveIngressLimits = DocumentArchiveIngressLimits {
    archive_bytes: 8 * 1024 * 1024,
    pack_bytes: 8 * 1024 * 1024,
    spr_bytes: 4 * 1024 * 1024,
};"""
folder_before = folder_after[:authority_start] + legacy_authority + folder_after[authority_end:]
assert (pinned / folder).read_text() in (folder_before, folder_after)

source = (live / ingress).read_text()
source = source.replace('#[cfg(test)]\n#[path = "💰️admission/🦀️.rs"]\nmod admission;\n\n', '')
assert source.count("receipt::allocation_failure(copied_bytes, error.allocated_bytes)") == 1
assert (pinned / ingress).read_text().count("pub type DocumentArchivePages =") == 1
mesh_after = (live / mesh).read_text()
assert mesh_after.count("ELEMENT_ARRAY_BUFFER_TARGET") == 2
assert mesh_after.count("pub fn step(") == (pinned / mesh).read_text().count("pub fn step(")

for relative, data in ((folder, folder_after), (ingress, source), (receipt, (live / receipt).read_text()), (mesh, mesh_after)):
    destination = pinned / relative
    destination.parent.mkdir(parents=True, exist_ok=True)
    if not destination.exists() or destination.read_text() != data:
        destination.write_text(data)
        print(relative, flush=True)
