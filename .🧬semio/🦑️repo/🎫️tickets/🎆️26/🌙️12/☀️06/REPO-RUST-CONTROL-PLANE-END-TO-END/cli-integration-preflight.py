"""🧪 Typecheck the complete Repo CLI before starting the next frozen release."""
from collections import Counter
from hashlib import file_digest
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
cli_package = package(root)
cli_deps = declared(cli_package)
bins = cli_package["bin"]
if {target["name"] for target in bins} != {"repo", "repo-dispatch"} or len(bins) != 2:
    raise ValueError("The two declared Repo binary targets are required")
if cli_package.get("features") or any(target.get("required-features") for target in bins):
    raise ValueError("The Repo binary preflight requires the default unfeatured Cargo targets")
for catalogue in (generated, generated.with_name("build-help.rs")):
    if catalogue.resolve(strict=True) != catalogue or not catalogue.is_file():
        raise ValueError(f"Physical retained CLI catalogue required: {catalogue}")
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
refresh = (
    "semio-framework-repo-installation",
    "semio-framework-repo-stage-lock",
    "semio-framework-agent-sessions",
    "semio-framework-repo-cargo-unit-hashes",
    "semio-framework-repo-cargo-gc-once",
)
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


def receipt(path, suffix):
    evidence = path.with_suffix(path.suffix + suffix)
    if evidence.resolve(strict=True) != evidence or not evidence.is_file():
        raise ValueError(f"Physical archive receipt required for {path}")
    return json.loads(evidence.read_bytes())


def authenticated_pair(archive):
    pair = archive, archive.with_suffix(".rlib")
    for path in pair:
        if path.resolve(strict=True) != path or not path.is_file():
            raise ValueError(f"Physical archive member required: {path}")
        proof = receipt(path, ".semio-key")
        with path.open("rb") as stream:
            if proof.get("version") != 1 or file_digest(stream, "sha256").hexdigest() != proof.get("sha256"):
                raise ValueError(f"Archive member differs from receipt: {path}")
    return pair


def recorded_archive(name, recorded):
    crate = name.replace("-", "_")
    identities = {svh for unit, svh in recorded if unit.rpartition("-")[0] == crate}
    if len(identities) != 1:
        raise ValueError(f"One recorded Rust identity required for {name}: {sorted(identities)}")
    expected, = identities
    alternatives = [archive for archive in matches(name) if receipt(archive, ".semio-deps")["svh"] == expected]
    if len(alternatives) != 1:
        raise ValueError(f"One physical managed archive required for {name} ({expected}): {len(alternatives)}")
    return authenticated_pair(alternatives[0])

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

    def dependencies(table, recorded=None):
        args = []
        for key, entry in table.items():
            name = actual_package(key, entry)
            if name in overrides:
                artifacts = (overrides[name],)
            elif recorded is not None:
                artifacts = recorded_archive(name, recorded)
            else:
                archive = selected.get(name)
                if archive is None:
                    archive = max(matches(name), key=lambda path: (votes[path.stem.removeprefix("lib")], path.stat().st_mtime_ns))
                artifacts = (archive, archive.with_suffix(".rlib"))
            for artifact in artifacts:
                args.extend(("--extern", f"{key.replace('-', '_')}={artifact}"))
        return args

    def compile_metadata(path, feature=(), out_dir=None, reference=None, binary=None):
        data = package(path)
        key = data["package"]["name"]
        declaration = data["lib"] if binary is None else binary
        source = (path.parent / declaration["path"]).resolve(strict=True)
        assert source.is_relative_to(workspace)
        name = key if binary is None else binary["name"]
        target = name.replace("-", "_")
        kind = "rlib" if binary is None else "bin"
        output = work / (f"lib{target}.rmeta" if binary is None else f"{target}.rmeta")
        edition = "2021" if binary is None else binary.get("edition", data["package"]["edition"])
        version = data["package"]["version"]
        if isinstance(version, dict):
            version = package(workspace / "Cargo.toml")["workspace"]["package"]["version"]
        env = {**os.environ, "CARGO_MANIFEST_DIR": str(path.parent), "CARGO_PKG_VERSION": version,
               "CARGO_PKG_NAME": key, "TMPDIR": directory, "TEMP": directory, "TMP": directory}
        if out_dir:
            env["OUT_DIR"] = str(out_dir)
        if binary is not None:
            env.update(CARGO_BIN_NAME=name, CARGO_CRATE_NAME=target)
        recorded = None
        if reference is not None:
            authenticated_pair(reference)
            recorded = receipt(reference, ".semio-deps")["dependencies"]
        flags = [value for name in feature for value in ("--cfg", f'feature="{name}"')]
        externs = dependencies(declared(data), recorded)
        if binary is not None:
            externs.extend(("--extern", f'{key.replace("-", "_")}={overrides[key]}'))
        command = [rustc, f"--edition={edition}", f"--crate-type={kind}", "--emit=metadata", "--crate-name", target,
                   "-Cdebug-assertions=no", "-L", f"dependency={work}", *flags,
                   *externs, source, "-o", output]
        print(f"Typechecking {name}", flush=True)
        result = subprocess.run(command, env=env)
        if result.returncode:
            raise SystemExit(result.returncode)
        if binary is None:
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
    for key in (out_of_space, "semio-framework-repo-capacity-command"):
        compile_metadata((root.parent / cli_deps[key]["path"] / "Cargo.toml").resolve(strict=True))
    for key in refresh:
        compile_metadata((root.parent / cli_deps[key]["path"] / "Cargo.toml").resolve(strict=True),
                         reference=selected[key])
    compile_metadata(policy)
    report = module / "📚️library/🏗️build/🧰️tool-setup/📋️report" / manifest_tail
    compile_metadata(report)
    compile_metadata(root, out_dir=generated.parent)
    for binary in bins:
        compile_metadata(root, out_dir=generated.parent, binary=binary)
    print(json.dumps({"compile": "repo-cli", "bins": [binary["name"] for binary in bins],
                      "source": str(workspace), "managedArchive": str(release)}))
