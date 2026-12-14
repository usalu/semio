#!/usr/bin/env python3
"""🧾 Produce a staged PDF declaration carve; invoke only on an isolated source overlay."""
import hashlib
import json
import os
import pathlib
import re
import sys
import tomllib
import zipfile

PDF = pathlib.Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf")
HUB = pathlib.Path("🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️shards/7️⃣1.7/✏️editors")
AGG = PDF / "📦️packages/🦀️rust/Cargo.toml"
DECL = PDF / "🧾️artifact-declaration/📦️packages/🦀️rust"
SCHEMA5 = PDF / "🏅️standards/7️⃣1.7/🪆️subsets/🧾️vt/🧬️schema/📦️packages/🦀️rust"
VT = PDF / "🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🧪️tests/🔬️pdf-snapshot-value/📦️packages/🦀️rust"
EXPECTED = {
    str(PDF / "🦀️.rs"): "11c4761f5aab857dc24510a5f9ab4e039b564c347804e01f2e379e9abb9e44c1",
    str(AGG): "63577b415c667aa479f76282c61a24c171675e71d3e7b8ed3686c7a21c18742d",
    str(PDF / "🧾️artifact-declaration/🦀️.rs"): "da86726069d0de060aab384e35060b257f8ac3b1d2486c1b7b664b4e80584ae1",
    str(HUB / "🦀️.rs"): "271d4f8f2432c90615e82356b938777132538a9aa76ca50949a097714918e8db",
    str(HUB / "📦️packages/🦀️rust/Cargo.toml"): "4d480abfcea45cd98364fce7b101529f9c3fcfcd8a6b7c486bb662d771d15db6",
    str(HUB / "🗂️base-a-e-h/🦀️.rs"): "ee2a0f42ef9d56ad7a01d15d47a733f7b0d92c0a3b071b12b2e49993f76515c5",
    str(HUB / "🗂️base-a-e-h/📦️packages/🦀️rust/Cargo.toml"): "12cffd73926035746e3c8487a416ee354b2c6e16f6d5f48a282f30a9ba20192e",
    str(HUB / "🗂️ua-vt-x/🦀️.rs"): "323b418f22912a90de6c025dcca96a254fb670577fe903e89cccc4248703aac8",
    str(HUB / "🗂️ua-vt-x/📦️packages/🦀️rust/Cargo.toml"): "ee0b1fb3b086bc9186346918df8c6761bb2ba046234336ddcb8fb1cdddf31230",
}

def replace_one(value, old, new):
    if value.count(old) != 1:
        raise ValueError(f"expected exactly one occurrence: {old!r}")
    return value.replace(old, new, 1)

def relative(origin, target):
    return pathlib.Path(os.path.relpath(target, origin)).as_posix()

def main():
    if not (len(sys.argv) == 2 or (len(sys.argv) == 3 and sys.argv[2] == "--apply") or (len(sys.argv) == 4 and sys.argv[2] == "--bundle")):
        raise SystemExit("usage: python carve-pdf.py STAGE [--apply | --bundle OUTPUT.zip]")
    stage = pathlib.Path(sys.argv[1]).resolve(strict=True)
    root = stage / "tree"
    live = pathlib.Path.cwd().resolve(strict=True)
    stage_manifest = stage / "stage.json"
    baseline = stage_manifest.read_bytes()
    metadata = json.loads(baseline)
    if metadata.get("version") != 1 or not isinstance(metadata.get("bases"), dict) or not root.is_dir():
        raise SystemExit("invalid sparse stage")
    def overlay(path):
        staged = root / path
        return staged if staged.exists() else live / path
    for name, expected in EXPECTED.items():
        actual = hashlib.sha256(overlay(name).read_bytes()).hexdigest()
        if actual != expected:
            raise SystemExit(f"preimage mismatch {name}: {actual}")
    if (root / DECL).exists() or (live / DECL).exists():
        raise SystemExit("declaration crate already exists")
    read = lambda p: overlay(p).read_text()
    writes = {}
    root_source = read(PDF / "🦀️.rs")
    before = '#[path = "🧾️artifact-declaration/🦀️.rs"]\nmod artifact_declaration;\npub use artifact_declaration::*;'
    writes[PDF / "🦀️.rs"] = replace_one(root_source, before, 'pub use semio_s_artifact_stdio_pdf_declaration::*;')
    namespace = root_source.split('#[path = "."]\npub mod standards {', 1)[1].split('\n#[path = "."]\npub mod examples {', 1)[0]
    namespace = '#[path = "."]\nmod standards {' + namespace
    namespace = replace_one(namespace, '                #[path = "🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🦀️.rs"]\n                mod component;\n                pub use component::*;\n\n', "")
    header = root_source.split(before, 1)[0]
    header += '#[path = "../../../🧾️artifact-declaration/🦀️.rs"]\nmod artifact_declaration;\npub use artifact_declaration::*;\n\n'
    declaration_root = header + namespace
    old_manifest = read(AGG)
    dep_block = old_manifest.split("[dependencies]\n", 1)[1].split("\n[features]", 1)[0]
    reference = declaration_root + read(PDF / "🧾️artifact-declaration/🦀️.rs")
    deps = []
    for line in dep_block.splitlines():
        if not line.strip():
            continue
        key = line.split("=", 1)[0].strip()
        if re.search(r"\b" + re.escape(key.replace("-", "_")) + r"\b", reference):
            deps.append(re.sub(r'path = "', 'path = "../', line))
    if len(deps) < 10:
        raise SystemExit("dependency extraction unexpectedly small")
    new_manifest = """[package]
workspace = "../../.."
name = "semio-s-artifact-stdio-pdf-declaration"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "PDF artifact declaration and executable registration"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "🦀️.rs"

[dependencies]
""" + "\n".join(deps) + "\n"
    tomllib.loads(new_manifest)
    writes[DECL / "Cargo.toml"] = new_manifest
    writes[DECL / "🦀️.rs"] = declaration_root
    writes[AGG] = replace_one(old_manifest, "[dependencies]\n", '[dependencies]\nsemio-s-artifact-stdio-pdf-declaration = { path = "../../🧾️artifact-declaration/📦️packages/🦀️rust" }\n')
    workspace = PDF / "Cargo.toml"
    writes[workspace] = replace_one(read(workspace), 'members = [\n', 'members = [\n    "🧾️artifact-declaration/📦️packages/🦀️rust",\n')
    for sub in [pathlib.Path(), pathlib.Path("🗂️base-a-e-h"), pathlib.Path("🗂️ua-vt-x")]:
        source = HUB / sub / "🦀️.rs"
        manifest = HUB / sub / "📦️packages/🦀️rust/Cargo.toml"
        text = read(source)
        text = text.replace("semio_s_artifact_stdio_pdf::editor::pdf17vt::", "semio_s_artifact_stdio_pdf_pdf_snapshot_value_tests::editor::pdf17vt::")
        text = re.sub(r"semio_s_artifact_stdio_pdf::editor::(pdf17(?:a|e|h|ua|x)?)::", r"semio_s_artifact_stdio_pdf_schema_5::editor::\1::", text)
        text = text.replace("semio_s_artifact_stdio_pdf::", "semio_s_artifact_stdio_pdf_declaration::")
        writes[source] = text
        needed = [("semio-s-artifact-stdio-pdf-declaration", DECL), ("semio-s-artifact-stdio-pdf-schema-5", SCHEMA5), ("semio-s-artifact-stdio-pdf-pdf-snapshot-value-tests", VT)]
        lines = [f'{name} = {{ path = "{relative(manifest.parent, target)}" }}' for name, target in needed if name.replace("-", "_") in text]
        writes[manifest] = replace_one(read(manifest), "semio-s-artifact-stdio-pdf = { workspace = true }", "\n".join(lines))
    bases = metadata["bases"]
    blobs = {}
    staged_before = {}
    too_long = []
    for path, content in writes.items():
        target = root / path
        units = len(str(target).encode("utf-16-le")) // 2
        if units > 256:
            too_long.append((units, path))
        if path.name == "Cargo.toml":
            tomllib.loads(content)
        name = path.as_posix()
        original = overlay(path)
        if original.exists():
            data = original.read_bytes()
            staged_before[name] = (target.exists(), data)
            if name in bases:
                base = stage / "base" / bases[name]
                if not base.is_file() or hashlib.sha256(base.read_bytes()).hexdigest() != bases[name]:
                    raise SystemExit(f"invalid existing base: {name}")
            else:
                if target.exists():
                    raise SystemExit(f"staged existing input without base: {name}")
                digest = hashlib.sha256(data).hexdigest()
                bases[name] = digest
                blobs[digest] = data
        else:
            if name in bases or (live / path).exists() or target.exists():
                raise SystemExit(f"new path already exists: {name}")
            staged_before[name] = (False, None)
    for units, path in sorted(too_long, reverse=True):
        print(f"STAGE PATH OVER 256 UTF-16 UNITS {units}: {path}")
    print("LONGEST RELATIVE UTF-16", max((len(str(path).encode("utf-16-le")) // 2, str(path)) for path in writes))
    print("LONGEST STAGE UTF-16", max((len(str(root / path).encode("utf-16-le")) // 2, str(path)) for path in writes))
    if len(sys.argv) == 3:
        if too_long:
            raise SystemExit("refusing long stage paths")
        if stage_manifest.read_bytes() != baseline:
            raise SystemExit("stage manifest changed")
        for path in writes:
            exists, data = staged_before[path.as_posix()]
            target = root / path
            if target.exists() != exists or (overlay(path).read_bytes() if data is not None else None) != data:
                raise SystemExit(f"stage or live input changed: {path}")
        for digest, data in blobs.items():
            blob = stage / "base" / digest
            if blob.exists():
                if blob.read_bytes() != data:
                    raise SystemExit(f"base hash collision: {digest}")
            else:
                with blob.open("xb") as handle:
                    handle.write(data)
        for path, content in writes.items():
            target = root / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(content)
        stage_manifest.write_text(json.dumps(metadata, ensure_ascii=False, indent=1) + "\n")
    if len(sys.argv) == 4:
        output = pathlib.Path(sys.argv[3]).resolve()
        allowed = pathlib.Path(__file__).resolve().parent / "🗑️generated"
        if not output.is_relative_to(allowed) or len(str(output).encode("utf-16-le")) // 2 > 256:
            raise SystemExit("bundle must be a short ticket-generated path")
        if stage_manifest.read_bytes() != baseline:
            raise SystemExit("stage manifest changed")
        entries = []
        contents = {}
        for path, content in writes.items():
            exists, old = staged_before[path.as_posix()]
            if (overlay(path).read_bytes() if old is not None else None) != old:
                raise SystemExit(f"stage or live input changed: {path}")
            candidate = content.encode()
            after = hashlib.sha256(candidate).hexdigest()
            contents[after] = candidate
            before = hashlib.sha256(old).hexdigest() if old is not None else None
            if old is not None:
                contents[before] = old
            entries.append({"path": path.as_posix(), "preimage": before, "candidate": after, "staged": exists, "base": bases.get(path.as_posix())})
        for digest in set(bases.values()):
            blob = stage / "base" / digest
            if blob.exists():
                data = blob.read_bytes()
                if hashlib.sha256(data).hexdigest() != digest:
                    raise SystemExit(f"base hash mismatch {digest}")
                contents[digest] = data
            elif digest in blobs:
                contents[digest] = blobs[digest]
        with output.open("xb") as handle:
            with zipfile.ZipFile(handle, "w", compression=zipfile.ZIP_DEFLATED) as archive:
                archive.writestr("manifest.json", json.dumps({"version": 1, "stageSha256": hashlib.sha256(baseline).hexdigest(), "files": entries}, ensure_ascii=False, indent=1) + "\n")
                for digest, data in contents.items():
                    archive.writestr("blobs/" + digest, data)
        print("BUNDLE", output)
    for path in writes:
        print(path)
    print(f"declaration direct dependencies: {len(deps)}; source lines: {len(declaration_root.splitlines())}")
    print("Validate exact dependency closure, 1.4/1.7 registrations, codecs and all seven editors with owned tooling.")

if __name__ == "__main__":
    main()
