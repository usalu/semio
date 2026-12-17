from pathlib import Path
import difflib, os

root = Path.cwd()
ticket = Path(__file__).resolve().parent
host = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host")
ownership = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧱️ownership")
module = ownership / "🧊️cold-authority.rs"
attachment = host / "🧊️cold-attachment.rs"
entry = host / "🦀️.rs"
owner_entry = ownership / "🦀️.rs"
manifest = host / "📦️packages/🦀️rust/Cargo.toml"
owner_manifest = ownership / "📦️packages/🦀️rust/Cargo.toml"
source = (ticket / "🗑️generated/cold-authority/owner.rs").read_text()
files = {}
def update(path, anchor, addition):
    old = (root / path).read_text()
    assert old.count(anchor) == 1, (path, anchor)
    files[path] = (old, old.replace(anchor, anchor + addition))
update(entry, '#[path = "📮️requests/🦀️.rs"]\npub mod requests;', '\npub use semio_plugin_original_job_ownership::cold_authority;\n#[path = "🧊️cold-attachment.rs"]\npub mod cold_attachment;')
update(owner_entry, 'use std::{mem::{ManuallyDrop,size_of,size_of_val},sync::Arc};', '\n#[path = "🧊️cold-authority.rs"]\npub mod cold_authority;')
old, candidate = files[owner_entry]
doc = "//! 🧱️ Original job ownership is independent of application requests and their nineteen field retirement."
assert candidate.count(doc) == 1
files[owner_entry] = (old, candidate.replace(doc, doc + "\n#![feature(allocator_api)]"))

owner_package = root / ownership / "📦️packages/🦀️rust"
relative_owner = os.path.relpath(owner_package, (root / manifest).parent)
update(manifest, 'semio-framework-trace = { workspace = true }', f'\nsemio-plugin-original-job-ownership = {{ path = "{relative_owner}" }}')
hash_package = root / "🧰️framework/🔨️modules/🔏️hash/📦️packages/🦀️rust"
os_package = root / "🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust"
owner_manifest_dir = (root / owner_manifest).parent
hash_rel = os.path.relpath(hash_package, owner_manifest_dir)
os_rel = os.path.relpath(os_package, owner_manifest_dir)
anchor = 'semio-framework-value = { path = "../../../../../../../../../🔨️modules/🌱️value/📦️packages/🦀️rust" }'
update(owner_manifest, anchor, f'\nsemio-framework-hash = {{ path = "{hash_rel}" }}\nsemio-os-kernel = {{ path = "{os_rel}" }}')
assert not (root / module).exists()
assert not (root / attachment).exists()
files[module] = ("", source)
files[attachment] = ("", (ticket / "cold-archive-attachment.rs").read_text())
patch = "".join("".join(difflib.unified_diff(old.splitlines(keepends=True), new.splitlines(keepends=True), fromfile="a/" + str(path), tofile="b/" + str(path))) for path, (old, new) in files.items())
(ticket / "cold-authority-owner.DRAFT.patch").write_text(patch)
print("Cold authority owner staged in lower ownership crate; registry and admission are not yet wired.")
