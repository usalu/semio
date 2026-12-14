#!/usr/bin/env python3
"""🧩 Prepare an additive PDF group dependency carve as a content-addressed bundle."""
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import tomllib
import zipfile

PDF = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf")
HUB = Path("🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf")
GROUPS = {
    "": ("c794335c5c7c0effd9b2c37b5f739d25dbcb45e028902fc34afb9815cc31a7ba", "0c816d226d32d77514c5edade5db2d0f933630416ecb1cf1cdc11edc79ec0f55"),
    "🧩️shards/4️⃣1.4": ("64f929d9f290718efe18710b1398948503a60be45f40cf8ae1539a8aa282efdb", "e1e3f69f810c03502c65e3d5b930fa1fe542599265a3c92451c0a208905dbb34"),
    "🧩️shards/4️⃣1.4/✏️editors": ("132990235c017b69bbe64d3f12edb9bddedc066d05c1a28c5888b5ebd9bb51af", "5ae443d49a54e3e424cb26169bf81663c638d68f10d2dec3c53b0bfd7d1bfbae"),
    "🧩️shards/4️⃣1.4/👁️viewers": ("3fe9f72042f98b6e496abfb95b729de4cfde15816029f53898ae5200fa5e48f9", "b9ece0eab2ae2a4c698621a51b861ce97c1d873054e8920716970ba82e5aa409"),
    "🧩️shards/7️⃣1.7/👁️viewers": ("f221a750a54e493b354292e47335653b13ca0e5970fe5447955b321fe7f464ff", "1b7b44693fb53c66bfaddcc81704a2e9d508157dd4b328d16ca2447c33df8091"),
    "🧩️shards/7️⃣1.7/👁️viewers/🗂️base-a-e-h": ("6c68763861f3559d6a4636a151762ae833e5dc15b437ea9fd0363a73286ff182", "ffa1c761e46c79fda9331db9a5b42fd5ce8ff58466c89ed07291efaa4c34dcfd"),
    "🧩️shards/7️⃣1.7/👁️viewers/🗂️ua-vt-x": ("fb2468df52b98894e6f61dadbca64944b08df56369c94578933598310407a505", "bdc02e43cf484c6903263d7a04886d549c134b0cb7fc4a0aeab048093561dd8e"),
}
OWNERS = {
    "semio-s-artifact-stdio-pdf-declaration": PDF / "🧾️artifact-declaration/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-pdf-schema-5": PDF / "🏅️standards/7️⃣1.7/🪆️subsets/🧾️vt/🧬️schema/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-pdf-mut-family-15": PDF / "🏅️standards/7️⃣1.7/🪆️subsets/🗄️a/🧬️schema/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-pdf-pdf-snapshot-value-tests": PDF / "🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🧪️tests/🔬️pdf-snapshot-value/📦️packages/🦀️rust",
    "semio-s-artifact-stdio-pdf-viewer": PDF / "🏅️standards/7️⃣1.7/🪆️subsets/🧾️vt/👁️viewer/📦️packages/🦀️rust",
}
SCHEMA = "semio-s-artifact-stdio-pdf-schema-5"
SNAPSHOT = "semio-s-artifact-stdio-pdf-pdf-snapshot-value-tests"
FAMILY = "semio-s-artifact-stdio-pdf-mut-family-15"
VIEWER = "semio-s-artifact-stdio-pdf-viewer"
DECL = "semio-s-artifact-stdio-pdf-declaration"
APP_TYPES = {
    **{("editor", name): SCHEMA for name in ("pdf14", "pdf14a", "pdf14x", "pdf17", "pdf17a", "pdf17e", "pdf17h", "pdf17ua", "pdf17x")},
    ("editor", "pdf17vt"): SNAPSHOT,
    **{("viewer", name): SCHEMA for name in ("pdf14", "pdf14a")},
    ("viewer", "pdf14x"): FAMILY,
    **{("viewer", name): SNAPSHOT for name in ("pdf17", "pdf17a", "pdf17e", "pdf17h", "pdf17ua", "pdf17x")},
    ("viewer", "pdf17vt"): VIEWER,
}

def digest(data):
    return hashlib.sha256(data).hexdigest()

def main():
    if len(sys.argv) not in (2, 4) or (len(sys.argv) == 4 and sys.argv[2] != "--bundle"):
        raise SystemExit("usage: python full-pdf-groups.py STAGE [--bundle OUTPUT.zip]")
    live = Path.cwd().resolve(strict=True)
    stage = Path(sys.argv[1]).resolve(strict=True)
    tree = stage / "tree"
    metadata_bytes = (stage / "stage.json").read_bytes()
    metadata = json.loads(metadata_bytes)
    if metadata.get("version") != 1 or not tree.is_dir():
        raise SystemExit("invalid stage")
    def overlay(path):
        staged = tree / path
        return staged if staged.exists() else live / path
    aggregate = overlay(PDF / "🦀️.rs").read_text()
    for (role, name), owner in APP_TYPES.items():
        marker = f"pub mod {name} {{"
        candidates = [m.start() for m in re.finditer(re.escape(marker), aggregate)]
        needle = f"pub use {owner.replace('-', '_')}::{role}::{name}::*;"
        if not any(needle in aggregate[start:start + 800] for start in candidates):
            raise SystemExit(f"aggregate reexport changed: {role}::{name} {owner}")
    if len(APP_TYPES) != 20:
        raise SystemExit("unexpected app roster")
    for package, target in OWNERS.items():
        manifest = overlay(target / "Cargo.toml")
        if not manifest.is_file() or tomllib.loads(manifest.read_text())["package"]["name"] != package:
            raise SystemExit(f"owner mismatch: {package}")
    for source_name in ("🦀️.rs", "Cargo.toml"):
        if not (tree / OWNERS[DECL] / source_name).is_file():
            raise SystemExit("stage lacks prior declaration carve")
    writes = {}
    sources = {}
    used_apps = set()
    for group, expected in GROUPS.items():
        base = HUB / group
        source = base / "🦀️.rs"
        manifest = base / "📦️packages/🦀️rust/Cargo.toml"
        before_source = overlay(source).read_bytes()
        before_manifest = overlay(manifest).read_bytes()
        if (digest(before_source), digest(before_manifest)) != expected:
            raise SystemExit(f"preimage mismatch: {group}")
        sources[source] = before_source
        sources[manifest] = before_manifest
        text = before_source.decode()
        def rewrite(match):
            role, name = match.group(1), match.group(2)
            owner = APP_TYPES.get((role, name))
            if owner is None:
                raise ValueError(f"unmapped app {role}::{name}")
            used_apps.add((role, name))
            return owner.replace("-", "_") + "::" + role + "::" + name + "::"
        text = re.sub(r"semio_s_artifact_stdio_pdf::(editor|viewer)::(pdf[0-9a-z]+)::", rewrite, text)
        text = text.replace("semio_s_artifact_stdio_pdf::", DECL.replace("-", "_") + "::")
        if "semio_s_artifact_stdio_pdf::" in text:
            raise SystemExit(f"unmapped aggregate source {source}")
        lines = []
        for package, target in OWNERS.items():
            if package.replace("-", "_") in text:
                relative = Path(os.path.relpath(target, manifest.parent)).as_posix()
                lines.append(f'{package} = {{ path = "{relative}" }}')
        old = "semio-s-artifact-stdio-pdf = { workspace = true }"
        original_manifest = before_manifest.decode()
        if original_manifest.count(old) != 1:
            raise SystemExit(f"aggregate manifest occurrence mismatch: {manifest}")
        new_manifest = original_manifest.replace(old, "\n".join(lines))
        tomllib.loads(new_manifest)
        writes[source] = text.encode()
        writes[manifest] = new_manifest.encode()
    if used_apps != set(APP_TYPES):
        raise SystemExit(f"app roster mismatch: {set(APP_TYPES) - used_apps}")
    if (stage / "stage.json").read_bytes() != metadata_bytes:
        raise SystemExit("stage changed during preparation")
    for path, data in sources.items():
        if overlay(path).read_bytes() != data:
            raise SystemExit(f"changed during preparation: {path}")
    rows = []
    blobs = {}
    for path, after in writes.items():
        before = sources[path]
        old, new = digest(before), digest(after)
        blobs[old], blobs[new] = before, after
        rows.append({"path": path.as_posix(), "preimage": old, "candidate": new, "base": metadata["bases"].get(path.as_posix()), "staged": (tree / path).exists()})
    print("FILES", len(rows), "APP TYPES", len(used_apps))
    print("MAX RELATIVE UTF-16", max(len(str(p).encode("utf-16-le")) // 2 for p in writes))
    print("MAX STAGE UTF-16", max(len(str(tree / p).encode("utf-16-le")) // 2 for p in writes))
    if len(sys.argv) == 4:
        output = Path(sys.argv[3]).resolve()
        allowed = Path(__file__).resolve().parent / "🗑️generated"
        if not output.is_relative_to(allowed) or len(str(output).encode("utf-16-le")) // 2 > 256:
            raise SystemExit("bundle output must be a short ticket-generated path")
        record = {"version": 1, "stageSha256": digest(metadata_bytes), "files": rows}
        with output.open("xb") as handle:
            with zipfile.ZipFile(handle, "w", compression=zipfile.ZIP_DEFLATED) as bundle:
                bundle.writestr("manifest.json", json.dumps(record, ensure_ascii=False, indent=1) + "\n")
                for key, data in blobs.items():
                    bundle.writestr("blobs/" + key, data)
        print("BUNDLE", output)
    for row in rows:
        print(row["preimage"], row["candidate"], row["path"])

if __name__ == "__main__":
    main()
