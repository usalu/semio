"""📂️ Gives the folder event log of the native sync actor its own crate, because sync-native outgrew its source bound, and brings every lock file in line with both manifests."""
import os, re

Y = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/"
N, F = Y + "🖥️native/", Y + "🖥️native/📥️lifted/🔄️sync/"
read = lambda path: open(path, encoding="utf8").read()

def write(path, text):
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    with open(path, "w", encoding="utf8") as out:
        out.write(text)

def swap(path, before, after):
    text = read(path)
    if after in text and before not in text:
        return
    assert text.count(before) == 1, (path, before, text.count(before))
    write(path, text.replace(before, after))

package = F + "📦️packages/🦀️rust"
to = lambda target: os.path.relpath(target, package)
O, M = "🧰️framework/🛍️products/💻️os/🔨️modules/", "🧰️framework/🔨️modules/"
rust = "/📦️packages/🦀️rust"
paths = {
    "semio-framework-hash": M + "🔏️hash", "semio-os-semio": O + "🧬️semio", "semio-os-spr": O + "📡️spr",
    "semio-os-store-blob-identity": M + "🧬️schema/🗿️artifact-reference/📦️blob/🧬️schema", "semio-os-store-space-member": O + "🏪️store/🧩️composition/👥️space-member",
    "semio-os-store-sync": O + "🏪️store/🔄️sync", "semio-os-store-text-io": O + "🏪️store/🚪️io", "semio-os-vcs": O + "🌿️vcs",
}
develop = {"semio-framework-value": (M + "🌱️value", "testkit"), "semio-os-store-sync": (O + "🏪️store/🔄️sync", "testing")}
for folder in [*paths.values(), *(folder for folder, _ in develop.values())]:
    assert os.path.exists(folder + rust + "/Cargo.toml"), folder
manifest = f'''[package]
workspace = "{to('.')}"
name = "semio-os-store-sync-folder"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "The folder event log, text and archive storage of the native Store sync actor"

[package.metadata.semio]
role = "framework"
id = "os-store-sync-folder"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-async = {{ workspace = true, features = ["entrypoint"] }}
''' + "".join(f'{name} = {{ path = "{to(folder + rust)}" }}\n' for name, folder in paths.items()) + "\n[dev-dependencies]\n" + "".join(f'{name} = {{ path = "{to(folder + rust)}", features = ["{feature}"] }}\n' for name, (folder, feature) in develop.items())
write(package + "/Cargo.toml", manifest)
write(package + "/📋️project.json", '{\n  "name": "@semio-tech/os-store-sync-folder-rs",\n  "tags": [\n    "scope:framework",\n    "language:rust"\n  ]\n}\n')
swap(F + "🦀️.rs", "//! 📥️ Items of `sync` that belong to `os-store-sync-native` (PLAN-OS-KERNEL-CRATES.md, Appendix C): lifted out of `🏪️store/🔄️sync/🦀️.rs`.", "//! 📂️ The folder a native Store sync actor persists into: its append-only event log, text mirror and archives.")
swap(F + "🦀️.rs", '#[cfg(any(test, feature = "testing"))]\nuse semio_os_store_sync::fixtures::*;', "#[cfg(test)]\nuse semio_os_store_sync::fixtures::*;")
swap(N + "🦀️.rs", '#[path = "📥️lifted/🔄️sync/🦀️.rs"]\npub mod lifted_sync;\n', "")
swap(N + "🦀️.rs", "pub use lifted_sync::{", "pub use semio_os_store_sync_folder::{")
swap(N + "🎭️actor/🦀️.rs", "use crate::lifted_sync::{", "use semio_os_store_sync_folder::{")
for path in ("🧪️tests/🔬️unit/🦀️.rs", "🧪️tests/🔬️unit/🎭️native-actor-tests-module/🦀️.rs"):
    swap(Y + path, "semio_os_store_sync_native::lifted_sync::{", "semio_os_store_sync_native::{")
native = N + "📦️packages/🦀️rust/Cargo.toml"
text = read(native)
for gone in ("semio-os-semio", "semio-os-store-space-member", "semio-framework-hash", "semio-os-store-blob-identity"):
    text = re.sub(rf"^{gone} = \{{.*\n", "", text, count=1, flags=re.M)
if "semio-os-store-sync-folder" not in text:
    text = text.replace("[dependencies]\n", '[dependencies]\nsemio-os-store-sync-folder = { path = "../../📥️lifted/🔄️sync/📦️packages/🦀️rust" }\n', 1)
write(native, text)
member = f'    "{N}📦️packages/🦀️rust",\n'
if package not in read("Cargo.toml"):
    swap("Cargo.toml", member, member + f'    "{package}",\n')

def declared(path, member):
    names = set()
    for section in re.split(r"^(?=\[)", read(path), flags=re.M):
        if re.match(r"\[(target\..*\.)?(dev-|build-)?dependencies\]" if member else r"\[(target\..*\.)?(build-)?dependencies\]", section):
            for row in re.findall(r"^([\w-]+)((?:\.workspace)? = .*)$", section, re.M):
                renamed = re.search(r'package = "([^"]+)"', row[1])
                names.add(renamed.group(1) if renamed else row[0])
    return names

def entry(name, old, text, member):
    listed = {row.split()[0]: row for row in re.findall(r'^ "([^"]+)",$', old, re.M)}
    rows = []
    for edge in sorted(declared(native if name.endswith("native") else package + "/Cargo.toml", member)):
        if not member and old and edge not in listed and edge != "semio-os-store-sync-folder":
            continue
        found = re.findall(rf'^name = "{re.escape(edge)}"\nversion = "([^"]+)"', text, re.M)
        assert found, (name, edge)
        rows.append(listed.get(edge) or (edge if len(found) == 1 else None))
        assert rows[-1], (name, edge, found)
    return f'[[package]]\nname = "{name}"\nversion = "0.1.0"\ndependencies = [\n' + "".join(f' "{row}",\n' for row in rows) + "]\n"

written = 0
for folder, folders, files in os.walk("."):
    folders[:] = [name for name in folders if name not in (".git", ".cache", "target", "node_modules", ".🧬semio")]
    if "Cargo.lock" not in files:
        continue
    path = os.path.join(folder, "Cargo.lock")
    text = read(path)
    block = re.search(r'\[\[package\]\]\nname = "semio-os-store-sync-native"\n.*?\n\]\n', text, re.S)
    if not block:
        continue
    text = re.sub(r'\[\[package\]\]\nname = "semio-os-store-sync-folder"\n.*?\n\]\n\n', "", text, flags=re.S)
    block = re.search(r'\[\[package\]\]\nname = "semio-os-store-sync-native"\n.*?\n\]\n', text, re.S)
    known = text.replace('name = "semio-os-store-sync-native"', 'name = "semio-os-store-sync-folder"\nversion = "0.1.0"\n\nname = "semio-os-store-sync-native"', 1)
    text = text[:block.start()] + entry("semio-os-store-sync-folder", "", known, folder == ".") + "\n" + entry("semio-os-store-sync-native", block.group(0), known, folder == ".") + text[block.end():]
    write(path, text)
    written += 1
print(written, "lock files written")
