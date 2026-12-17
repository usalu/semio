"""🪪 Reconcile the mounted activation source custody chain on coordinator sources."""

import hashlib
import json
import sys
import zipfile
from pathlib import Path


PREFIX = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
PAIRS = {
    "⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🛎️app-cell/🦀️.rs": ("6b0377d9", "e8e869bb"),
    "⚛️reactor/🏃️runtime/📦️instances/🚪️opening/🦀️.rs": ("4c7f2835", "1770dd9a"),
    "📜️declaration/👁️view/🔭️artifact-view/🦀️.rs": ("2c0ac5c9", "546490a1"),
    "🧵️instance/👷️jobs/📥️staging/🧱️components/🦀️.rs": ("56f6bb90", "d28f3800"),
    "🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs": ("5814d5e7", "52bae120"),
    "⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🧯️cleanup-pumps/🦀️.rs": ("75b2e670", "aeeb83e0"),
}


def digest(body):
    return hashlib.sha256(body).hexdigest()


def source_pairs(archive):
    document = json.loads(archive.read("manifest.json"))
    authoritative = document["entries"].copy()
    for change in sorted(document["matches"], key=lambda row: row["hlc"]):
        authoritative[change["path"]] = change
    for index, (path, local) in enumerate(document["live"].items()):
        if not path.startswith(PREFIX):
            continue
        row = authoritative[path]
        assert row["operation"] == "put" and local
        peer_body = archive.read("peer/" + row["sha256"])
        local_body = archive.read(f"live/{index}")
        assert digest(peer_body) == row["sha256"] and digest(local_body) == local
        yield path.removeprefix(PREFIX), (row["sha256"], peer_body.decode(), local_body.decode())


def splice(source, marker, insert):
    if source.count(marker) != 1 or insert in source:
        raise ValueError(f"Ambiguous mount activation anchor {marker!r}")
    return source.replace(marker, marker + insert)


def pick(source, opening, following):
    start = source.index(opening)
    end = source.index(following, start)
    return source[start:end]


root = Path(sys.argv[1]) / "🗑️generated"
source = {}
for basename in ("draw-mounted-chain-current-dec12.zip", "draw-activation-custody-current-dec12.zip", "draw-activation-binding-current-dec12.zip"):
    with zipfile.ZipFile(root / basename) as archive:
        source.update(source_pairs(archive))

output = {}
for path, (old, new) in PAIRS.items():
    base, peer, local = source[path]
    assert base.startswith(old) and digest(local.encode()).startswith(new), path
    output[path] = local

opening = "⚛️reactor/🏃️runtime/📦️instances/🚪️opening/🦀️.rs"
cold = "            list.insert_admitted(id, std::sync::Arc::new(RuntimeAppCell::new(AppInstance { id, app, surface_contexts: Default::default() }, runtime.mounted_policy)));"
assert output[opening].count(cold) == 1
output[opening] = output[opening].replace(cold, """            let cell = std::sync::Arc::new(RuntimeAppCell::new(AppInstance { id, app, surface_contexts: Default::default() }, runtime.mounted_policy));
            cell.bind_activation();
            list.insert_admitted(id, cell);""")

requests = "🌐host/📮️requests/🦀️.rs"
base, peer, local = source[requests]
assert base.startswith("979de75b") and digest(local.encode()).startswith("4d192e70")
lease = pick(local, "/// 🪪️ A live mounted allocation", '#[path = "🎯️cancel-exact/🦀️.rs"]')
output[requests] = splice(peer, "pub use retained::SharedRequestReceiver;\n", lease)

reactor = "⚛️reactor/🔌️app/🦀️.rs"
base, peer, local = source[reactor]
with zipfile.ZipFile(root / "draw-release-independent-peer-dec12.zip") as release:
    guards = json.loads(release.read("stage.json"))["bases"]
    assert guards[PREFIX + reactor] == base
    peer = release.read("tree/" + PREFIX + reactor).decode()
    assert digest(peer.encode()).startswith("a67e3216")
exports = "pub use semio_plugin_decl_app::{ActivationLease,ActivationOwner};\n"
bind = "    /// 🔑️ Binds the resident activation before the app is published.\n    fn bind_activation_lease(&mut self, _lease: ActivationLease) {}\n"
assert exports in local and bind in local
anchor = local[:local.index(exports)].splitlines(keepends=True)[-1]
trait_open = "pub trait PluginApp: Send + 'static {\n"
output[reactor] = splice(splice(peer, anchor, exports), trait_open, bind)

declaration = "📜️declaration/🧩️app/🦀️.rs"
_, peer, local = source[declaration]
exports = "pub use semio_plugin_actor_host::requests::{ActivationLease,ActivationOwner};\n"
assert exports in local
anchor = local[:local.index(exports)].splitlines(keepends=True)[-1]
output[declaration] = splice(peer, anchor, exports)

package = "📦️packages/🦀️rust/🦀️.rs"
_, peer, local = source[package]
exports = "pub use semio_plugin_decl_app::ActivationLease;\n"
assert exports in local and exports not in peer and peer.endswith("\n")
output[package] = peer + exports

for path, known_base, known_local, expected in (
    ("🧵️instance/🔌️plugin-app-impl/🦀️.rs", "4eb75be4", "b21b2473", "self.tools.mounted_activation_lease = Some(lease);"),
    ("🧵️instance/🧱️construction/📦️original/🦀️.rs", "c54a769d", "17050c93", "PluginApp::bind_activation_lease("),
):
    base, peer, local = source[path]
    assert base.startswith(known_base) and digest(local.encode()).startswith(known_local)
    method = next(line for line in local.splitlines(keepends=True) if "fn bind_activation_lease(" in line)
    start = local.index(method)
    final = start + len(method)
    if expected not in method:
        final = local.index("\n    }", start) + len("\n    }\n")
    binding = local[start:final]
    assert expected in binding and "fn bind_activation_lease(" not in peer
    before = next(line for line in reversed(local[:start].splitlines(keepends=True)) if line.strip())
    output[path] = splice(peer, before, binding)

manifest = {
    "version": 1,
    "id": "draw-mounted-activation-custody-dec12",
    "lane": "agent",
    "title": "Reconcile Draw Mounted Activation Custody",
    "bases": {PREFIX + path: source[path][0] for path in output},
    "deletes": [],
}
with zipfile.ZipFile(root / "draw-mounted-activation-custody-dec12.zip", "w", zipfile.ZIP_DEFLATED) as stage:
    for name, body in {"stage.json": json.dumps(manifest, ensure_ascii=False).encode(),
                       **{"tree/" + PREFIX + path: text.encode() for path, text in output.items()}}.items():
        stage.writestr(zipfile.ZipInfo(name), body, compress_type=zipfile.ZIP_DEFLATED)
print(json.dumps({path: digest(text.encode()) for path, text in output.items()}, indent=2, ensure_ascii=False))
