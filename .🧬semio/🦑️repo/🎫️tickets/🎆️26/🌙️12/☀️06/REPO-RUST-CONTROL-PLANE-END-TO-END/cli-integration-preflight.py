"""🧪 Typecheck the complete Repo CLI before starting the next frozen release."""
from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import tomllib

workspace, release, rustc = (Path(arg).resolve(strict=True) for arg in sys.argv[1:4])
module = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
manifest_tail = Path("📦️packages/🦀️rust/Cargo.toml")
root = module / "⌨️cli" / manifest_tail
policy = module / "📚️library/⚖️laws/🧰️direct-tool-spawn" / manifest_tail
generated, = (release / "semio-framework-repo-cli").glob("*/out/build-verbs.rs")
package = lambda file: tomllib.loads(file.read_text())
declared = lambda data: data.get("dependencies", {}) | data.get("target", {}).get("cfg(unix)", {}).get("dependencies", {})
cli_deps = declared(package(root))
policy_deps = declared(package(policy))
overrides = {}
selected = {}

def actual_package(key, entry):
    return entry.get("package", key)

def matches(name):
    target = name.replace("-", "_")
    return [path for path in (release / name).glob(f"*/out/lib{target}-*.rmeta")
            if path.stem.endswith("-" + path.parents[1].name) and path.with_suffix(".rlib").is_file()]

direct = {actual_package(key, entry) for key, entry in (cli_deps | policy_deps).items()}
out_of_space = "semio-framework-repo-cargo-out-of-space"
out_of_space_manifest = (root.parent / cli_deps[out_of_space]["path"] / "Cargo.toml").resolve(strict=True)
for name in sorted(direct - {"semio-framework-repo-tool-spawn-policy", out_of_space}):
    alternatives = matches(name)
    if not alternatives:
        raise ValueError(f"No managed archive for {name}")
    selected[name] = alternatives

def metadata(path):
    return subprocess.check_output([rustc, "-Zls=root", path], text=True)

votes = Counter()
for alternatives in selected.values():
    if len(alternatives) == 1:
        votes.update(name for name in re.findall(r"^\d+ (\S+-[0-9a-f]{16}) hash ", metadata(alternatives[0]), re.MULTILINE))
for name, alternatives in selected.items():
    ranking = lambda path: votes[path.stem.removeprefix("lib")]
    selected[name] = max(alternatives, key=lambda path: (ranking(path), path.stat().st_mtime_ns))

def dependency_identity(path, name):
    lines = metadata(path)
    identities = set(re.findall(rf"^\d+ {name}-(\S+) hash ", lines, re.MULTILINE))
    return identities

basis = selected["semio-framework-repo-test-runner"]
json_id, = dependency_identity(basis, "serde_json")
serde_id, = dependency_identity(basis, "serde")
for name, identity in (("serde_json", json_id), ("serde", serde_id)):
    options = list((release / name).glob(f"*/out/lib{name}-{identity}.rmeta"))
    archive, = [file for file in options if file.with_suffix(".rlib").is_file()]
    selected[name] = archive

with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated", prefix="cli-check-") as directory:
    work = Path(directory)
    for artifact in release.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll"}:
            link = work / artifact.name
            if not link.exists():
                link.symlink_to(artifact)

    def dependencies(table):
        args = []
        for key, entry in table.items():
            name = actual_package(key, entry)
            if name in overrides:
                artifacts = (overrides[name],)
            else:
                archive = selected.get(name)
                if archive is None:
                    archive = max(matches(name), key=lambda path: (votes[path.stem.removeprefix("lib")], path.stat().st_mtime_ns))
                artifacts = (archive, archive.with_suffix(".rlib"))
            for artifact in artifacts:
                args.extend(("--extern", f"{key.replace('-', '_')}={artifact}"))
        return args

    def compile_metadata(path, feature=(), out_dir=None):
        data = package(path)
        key = data["package"]["name"]
        source = (path.parent / data["lib"]["path"]).resolve(strict=True)
        assert source.is_relative_to(workspace)
        target = key.replace("-", "_")
        output = work / f"lib{target}.rmeta"
        version = data["package"]["version"]
        if isinstance(version, dict):
            version = package(workspace / "Cargo.toml")["workspace"]["package"]["version"]
        env = {**os.environ, "CARGO_MANIFEST_DIR": str(path.parent), "CARGO_PKG_VERSION": version,
               "CARGO_PKG_NAME": key, "TMPDIR": directory, "TEMP": directory, "TMP": directory}
        if out_dir:
            env["OUT_DIR"] = str(out_dir)
        flags = [value for name in feature for value in ("--cfg", f'feature="{name}"')]
        command = [rustc, "--edition=2021", "--crate-type=rlib", "--emit=metadata", "--crate-name", target,
                   "-Cdebug-assertions=no", "-L", f"dependency={work}", *flags,
                   *dependencies(declared(data)), source, "-o", output]
        print(f"Typechecking {key}", flush=True)
        subprocess.run(command, env=env, check=True)
        overrides[key] = output

    registry = "semio-framework-tool-registry"
    registry_archive = selected[registry]
    registry_manifest = (policy.parent / policy_deps[registry]["path"] / "Cargo.toml").resolve(strict=True)
    identity = metadata(registry_archive)
    if '"pins"' not in identity or '"resolve"' not in identity:
        data = package(registry_manifest)
        active = set(data["features"]["pins"]) | set(data["features"]["resolve"])
        conditional = {key for key, entry in declared(data).items() if entry.get("optional") and f"dep:{key}" not in active}
        if conditional:
            raise ValueError(f"Unresolved feature dependencies: {sorted(conditional)}")
        compile_metadata(registry_manifest, ("pins", "resolve"))
    compile_metadata(out_of_space_manifest)
    compile_metadata(policy)
    report = module / "📚️library/🏗️build/🧰️tool-setup/📋️report" / manifest_tail
    compile_metadata(report)
    compile_metadata(root, out_dir=generated.parent)
    print(json.dumps({"compile": "repo-cli", "source": str(workspace), "managedArchive": str(release)}))
