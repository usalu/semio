"""🧾 Compare glTF component receipts, core and declaration bytes, and exact source rows."""
import argparse
import gzip
import hashlib
import json
import re
from pathlib import Path, PurePosixPath


def fail(message):
    raise SystemExit(message)


def member(root, name):
    relative = PurePosixPath(name)
    if relative.is_absolute() or not relative.parts or ".." in relative.parts or "\\" in name:
        fail(f"Out-of-root inventory member: {name}")
    path = root.joinpath(*relative.parts)
    if not path.resolve().is_relative_to(root):
        fail(f"Out-of-root inventory member: {name}")
    return path


def checksum(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def read(root, name):
    return json.loads(member(root, name).read_bytes())


COMPONENT_CORE = re.compile(r"[.]core[0-9]*[.]wasm$")


def verify_source_rows(root, rows, label):
    """🔍 Report source drift across the receipt before refusing publication."""
    sample = []
    differences = 0
    for name, expected in rows:
        path = member(root, name)
        digest = checksum(path) if path.is_file() else None
        if digest != expected:
            differences += 1
            if len(sample) < 12:
                sample.append(name)
    if differences:
        files = "\n".join(sample)
        fail(f"{label} differs: {files}\n{differences} source row(s) differ")


def check_output(root, plugin, owner, frozen, workspace=None):
    module_name = "🗄️stdio" if plugin == "stdio" else "🔺️stdio-mesh"
    directory = member(root, module_name)
    manifest = read(directory, ".semio-artifact.json")
    receipt = read(directory, "🧾️receipt.json")
    sources = read(directory, "🧾️sources.json")
    transpile = read(directory, "🧾️transpile.json")
    if manifest["owner"] != owner or receipt["pluginId"] != plugin:
        fail(f"{plugin} owner or receipt identity mismatch")
    if receipt["schema"] != "semio.plugin.component-receipt/v1" or receipt["profile"] != "release" or receipt["target"] != "wasm32-wasip2":
        fail(f"{plugin} is missing the expected release component receipt")
    if sources["sourceTreeDigest"] != receipt["sourceTreeDigest"]:
        fail(f"{plugin} source tree digest differs across receipts")
    if checksum(member(directory, "🧾️receipt.json")) != transpile["componentReceiptSha256"] or receipt["wasmSha256"] != transpile["rawComponentSha256"]:
        fail(f"{plugin} transpile receipt refers to another component")
    if checksum(member(directory, "🛂️.descriptor.semio")) != receipt["semanticDescriptorSha256"]:
        fail(f"{plugin} semantic descriptor digest differs from its receipt")

    names = set(manifest["files"])
    discovered = {
        file.relative_to(directory).as_posix()
        for file in directory.rglob("*")
        if file.is_file() and file != directory / ".semio-artifact.json"
    }
    if discovered != names or len(names) != len(manifest["files"]):
        fail(f"{plugin} publication inventory differs: {sorted(names ^ discovered)[:12]}")

    files = {item["path"]: item for item in transpile["transpile"]["files"]}
    for core in transpile["optimized"]:
        optimized = core["observation"]["files"]
        if len(optimized) != 1 or core["core"] not in files:
            fail(f"{plugin} incomplete optimized core receipt")
        files[core["core"]] = optimized[0]
    if set(files) - names:
        fail(f"{plugin} transpiled files are absent from the publication inventory")
    for name, metadata in files.items():
        path = member(directory, name)
        if path.suffix == ".js":
            continue
        if path.stat().st_size != metadata["bytes"] or checksum(path) != metadata["sha256"]:
            fail(f"{plugin} published bytes differ: {name}")

    if plugin == "stdio-mesh":
        descriptor = read(directory, "🔣️.json")
        expected_roles = {"s.stdio.gltf@2.0/*#editor", "s.stdio.gltf@2.0/*#viewer"}
        if not expected_roles.issubset(app["id"] for app in descriptor["manifest"]["apps"]):
            fail("The mesh component is missing the glTF editor or viewer")
        demo = [asset for asset in descriptor["assets"] if PurePosixPath(asset["name"]).name.endswith("demo.glb")]
        demo_sources = [(path, digest) for path, digest in sources["rows"] if path.endswith("/🧊️demo.glb")]
        if len(demo) != 1 or not any(digest == demo[0]["sha256"] for _, digest in demo_sources):
            fail("The mesh descriptor is missing Demo or its matching source digest")

    verify_source_rows(frozen, sources["rows"], f"{plugin} source cut")
    if workspace is not None:
        verify_source_rows(workspace, sources["rows"], f"{plugin} working source")
    print(f"{plugin}: {len(names)} published files, {len(sources['rows'])} source rows, {receipt['sourceTreeDigest']}", flush=True)
    cores = {
        f"🔌️plugin-modules/{module_name}/{name}": {"bytes": metadata["bytes"], "sha256": metadata["sha256"]}
        for name, metadata in files.items() if COMPONENT_CORE.search(name)
    }
    if not cores:
        fail(f"{plugin} has no verified component cores")
    return cores


def verify_packed_cores(candidate, verified):
    """🔗 Match the held build cores to the decoded bytes in the packed candidate."""
    if not verified:
        fail("No verified native component cores")
    modules = {PurePosixPath(name).parts[:2] for name in verified}
    files = read(candidate, "semio-release.json")["files"]
    rows = [
        row for row in files
        if PurePosixPath(row["path"]).parts[:2] in modules
        and row["path"].endswith((".wasm", ".wasm.gz.bin"))
    ]
    listed = {row["path"]: row for row in rows}
    expected = {}
    for name, metadata in verified.items():
        precompressed = name + ".gz.bin"
        packed = f"{name[:-5]}-{metadata['sha256'][:16]}.wasm.gz.bin"
        expected[precompressed if precompressed in listed else packed] = metadata
    if set(expected) != set(listed) or len(rows) != len(listed):
        fail("Packed glTF core inventory differs from the verified native build")
    for name, metadata in expected.items():
        if listed[name].get("content") != metadata:
            fail(f"Packed glTF core content metadata differs: {name}")
        sha = hashlib.sha256()
        remaining = metadata["bytes"] + 1
        try:
            with gzip.open(member(candidate, name), "rb") as decoded:
                while remaining:
                    chunk = decoded.read(min(remaining, 1 << 20))
                    if not chunk:
                        break
                    sha.update(chunk)
                    remaining -= len(chunk)
        except (OSError, EOFError):
            fail(f"Packed glTF core decoded bytes are unreadable: {name}")
        if remaining != 1 or sha.hexdigest() != metadata["sha256"]:
            fail(f"Packed glTF core decoded bytes differ: {name}")
    print(f"Verified the decoded bytes of {len(expected)} packed glTF component cores", flush=True)


def resolve_descriptor_cut(path):
    """📸️ Resolves the unique frozen source identity emitted by browser-describe."""
    pattern = re.compile(r"\[snapshot\] source root (.+) digest ([0-9a-f]{64})")
    matches = set()
    with path.open(encoding="utf-8") as log:
        for line in log:
            if line.startswith("[script] "):
                try:
                    event = json.loads(line[len("[script] "):])
                except json.JSONDecodeError:
                    continue
                if event == {"owner": "workspace-root", "command": "dev", "stage": "loading"}:
                    matches.clear()
            elif match := pattern.fullmatch(line.rstrip("\r\n")):
                matches.add(match.groups())
    if len(matches) != 1:
        fail("The descriptor log does not identify one frozen source cut")
    location, digest = matches.pop()
    root = Path(location).resolve(strict=True)
    metadata = read(root, ".snapshot.json")
    if metadata.get("version") != 1 or metadata.get("digest") != digest:
        fail("The descriptor log source digest differs from its frozen cut")
    return root


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("modules", type=Path)
    parser.add_argument("source_cut", type=Path, nargs="?")
    parser.add_argument("--descriptor-log", type=Path)
    parser.add_argument("--candidate", type=Path)
    parser.add_argument("--workspace", type=Path)
    args = parser.parse_args()
    modules = args.modules.resolve(strict=True)
    if (args.source_cut is None) == (args.descriptor_log is None):
        parser.error("Provide one frozen source cut or descriptor log")
    frozen = resolve_descriptor_cut(args.descriptor_log) if args.descriptor_log else args.source_cut.resolve(strict=True)
    composition = "🌎️hub/🧩️compositions/🗄️stdio"
    component = "🧩️component/📦️packages/🦀️rust/Cargo.toml:browser"
    workspace = args.workspace.resolve(strict=True) if args.workspace is not None else None
    cores = check_output(modules, "stdio-mesh", f"{composition}/🧩️extensions/🔺️mesh/{component}", frozen, workspace)
    cores.update(check_output(modules, "stdio", f"{composition}/{component}", frozen, workspace))
    if args.candidate is not None:
        verify_packed_cores(args.candidate.resolve(strict=True), cores)


if __name__ == "__main__":
    main()
