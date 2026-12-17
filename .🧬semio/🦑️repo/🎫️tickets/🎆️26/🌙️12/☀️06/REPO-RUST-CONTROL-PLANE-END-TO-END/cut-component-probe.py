"""🧪 Run exact Repo component tests against the selected frozen compiler lane."""
from argparse import ArgumentParser
import os
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

parser = ArgumentParser()
parser.add_argument("component", choices=("adoption","spawn","records","tools","graphql-fs","tools-report"))
parser.add_argument("--ready", action="store_true")
parser.add_argument("--compile-leaves", action="store_true")
parser.add_argument("--real-fleet", action="store_true")
parser.add_argument("--warm-receipt", nargs=3, metavar=("TOOLS", "PROGRAM", "PIN"))
parser.add_argument("cut", type=Path)
parser.add_argument("release", type=Path)
args = parser.parse_args()
cut = args.cut.resolve(strict=True)
release = args.release.resolve(strict=True)

modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
if args.component == "adoption":
    source = cut / modules / "⌨️cli/🧭️repo-cli/🏃️script-runtime/📥️adoption"
elif args.component == "spawn":
    source = Path.cwd() / modules / "📚️library/⚖️laws/🧰️direct-tool-spawn"
elif args.component == "tools":
    source = Path.cwd() / modules / "📚️library/🏗️build/🧰️native-tools"
elif args.component == "tools-report":
    source = Path.cwd() / modules / "📚️library/🏗️build/🧰️tool-setup/📋️report"
elif args.component == "graphql-fs":
    source = Path.cwd() / modules / "🔗️graphql/🗄️fs-context"
else:
    source = Path.cwd() / "🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record"

manifest = source / "📦️packages/🦀️rust/Cargo.toml"
component_package = tomllib.loads(manifest.read_text())
test_dependencies = component_package.get("dev-dependencies", {})
entries = {**component_package["dependencies"], **test_dependencies}
dependencies = {}

def managed_archive(package):
    library = package.replace("-", "_")
    matches = [
        f for f in (release / package).glob(f"*/out/lib{library}-*.rlib")
        if f.name.endswith(f"-{f.parents[1].name}.rlib") and f.with_suffix(".rmeta").is_file()
    ]
    return max(matches, key=lambda path: path.stat().st_mtime_ns) if matches else None

for key, value in entries.items():
    archive = managed_archive(value.get("package", key))
    if archive:
        dependencies[key.replace("-", "_")] = archive

leaves = {
    "spawn": ("semio-framework-ecma-syntax", "semio-framework-rust-syntax", "semio-framework-tool-registry"),
    "adoption": ("semio-framework-process-owned-child", "semio-framework-repo-launcher-workspaces",
        "semio-framework-repo-cli-launcher-context"),
    "records": ("semio-framework-repo-metrics",),
    "tools": ("semio-framework-process-owned-child",),
    "graphql-fs": (),
    "tools-report": (),
}[args.component]
can_build = set(name.replace("-", "_") for name in leaves) if args.compile_leaves else set()
extras = {
    "adoption": ("semio-framework-store-gate", "semio-framework-runtime-language", "semio-framework-schema-validator"),
    "records": ("serde", "semio-framework-repo-workspace", "semio-framework-repo-model"),
}
extra = extras.get(args.component, ()) if can_build else ()
for name in extra:
    archive = managed_archive(name)
    if archive:
        dependencies[name.replace("-", "_")] = archive
missing = {key.replace("-", "_") for key in (*entries, *extra)} - dependencies.keys() - can_build
if missing:
    import sys
    print("Waiting for managed Rust archives: " + ", ".join(sorted(missing)), file=sys.stderr)
    raise SystemExit(75)
if args.ready:
    raise SystemExit(0)

toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
root = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(dir=root, prefix="cc-") as directory:
    work = Path(directory).resolve()
    for artifact in release.glob("*/*/out/*"):
        if artifact.suffix not in (".rlib", ".rmeta", ".dylib", ".so", ".dll"): continue
        link = work / artifact.name
        if not link.exists(): link.symlink_to(artifact)
    env = {**os.environ, "SDKROOT": "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk",
           "CARGO_MANIFEST_DIR": str(manifest.parent), "TMPDIR": str(work), "TMP": str(work), "TEMP": str(work)}
    env.pop("SEMIO_REAL_FLEET_RUNTIME", None)
    if args.component == "graphql-fs":
        env["SEMIO_TEST_ARTIFACT_DIR"] = str(work)
    if args.real_fleet and args.component == "adoption":
        env["SEMIO_REAL_FLEET_RUNTIME"] = "1"
    rustc = [str(toolchain/"bin/rustc"), "--edition=2021", "-Zunstable-options",
             "-Clinker-flavor=darwin-lld", f"-Clinker={linker}", "-L", f"dependency={work}"]

    def external_flags(names):
        flags = []
        for name in names:
            library = dependencies[name]
            metadata = library.with_suffix(".rmeta")
            for artifact in (metadata, library) if metadata.is_file() else (library,):
                flags.extend(("--extern", f"{name}={artifact}"))
        return flags

    def compile_leaf(name, package_manifest, extern_names=(), feature=None):
        target = name.replace("-", "_")
        package = tomllib.loads(package_manifest.read_text())
        source_file = (package_manifest.parent / package["lib"]["path"]).resolve(strict=True)
        assert package["package"]["name"] == name and source_file.is_relative_to(cut)
        args = external_flags(extern_names)
        if feature:
            args.extend(("--cfg", f'feature="{feature}"'))
        leaf_archive = work / f"lib{target}.rlib"
        subprocess.run([*rustc, "--crate-name", target, "--crate-type=rlib", *args, str(source_file), "-o", str(leaf_archive)],
                       env={**env, "CARGO_MANIFEST_DIR": str(package_manifest.parent)}, check=True)
        dependencies[target] = leaf_archive

    if can_build and args.component == "spawn":
        leaf_manifests = {
            name: cut / (manifest.parent / entries[name]["path"] / "Cargo.toml").resolve().relative_to(Path.cwd())
            for name in leaves
        }
        for name in leaves[:2]:
            if name.replace("-", "_") not in dependencies:
                compile_leaf(name, leaf_manifests[name])
        registry = leaves[2]
        if registry.replace("-", "_") not in dependencies:
            registry_manifest = leaf_manifests[registry]
            toml_syntax = "semio-framework-toml-syntax"
            pin_dependency = tomllib.loads(registry_manifest.read_text())["dependencies"][toml_syntax]["path"]
            compile_leaf(toml_syntax, (registry_manifest.parent / pin_dependency / "Cargo.toml").resolve(strict=True))
            compile_leaf(registry, registry_manifest, ("semio_framework_filesystem_workspace",
                "semio_framework_schema_validator", "semio_framework_toml_syntax", "serde_json"), feature="pins")

    def metadata_of(library):
        return subprocess.check_output([rustc[0], "-Zls=root", library.with_suffix(".rmeta")], text=True, env=env)

    def metadata_ids(metadata, crate):
        return set(re.findall(rf"^\d+ {crate}-(\S+) hash ", metadata, re.MULTILINE))

    def select_serde(basis):
        metadata = metadata_of(basis)
        for name in ("serde", "serde_json"):
            identities = metadata_ids(metadata, name)
            if not identities and name == "serde":
                cores = metadata_ids(metadata, "serde_core")
                for candidate in (release / name).glob("*/out/*.rlib"):
                    if candidate.name.endswith(f"-{candidate.parents[1].name}.rlib") and metadata_ids(metadata_of(candidate), "serde_core") == cores:
                        dependencies[name] = candidate
                        break
            if identities:
                identity, = identities
                archive, = (release / name).glob(f"*/out/lib{name}-{identity}.rlib")
                dependencies[name] = archive

    if args.component == "tools-report":
        basis = managed_archive("semio-framework-repo-tool-report")
        if basis is not None:
            select_serde(basis)
        env["SEMIO_TEST_ARTIFACT_DIR"] = str(work)
    elif args.component == "records":
        select_serde(dependencies.get("semio_framework_repo_metrics") or dependencies["semio_framework_repo_model"])
    elif args.component == "graphql-fs":
        select_serde(dependencies["semio_framework_repo_graphql"])
    elif args.component == "spawn":
        registry = "semio_framework_tool_registry"
        builds = (release / registry.replace("_", "-")).glob(f"*/out/lib{registry}-*.rlib")
        pinned = [build for build in builds
                  if build.name.endswith(f"-{build.parents[1].name}.rlib") and build.with_suffix(".rmeta").is_file()
                  and metadata_ids(metadata_of(build), "semio_framework_toml_syntax")]
        if pinned:
            dependencies[registry] = max(pinned, key=lambda archive: archive.stat().st_mtime_ns)
            select_serde(dependencies[registry])
        else:
            dependencies.pop(registry, None)
            if not can_build:
                raise SystemExit("Waiting for the managed tool-registry archive with its pins feature")

    if can_build and args.component in ("adoption", "records", "tools"):
        for name in leaves:
            if name.replace("-", "_") in dependencies:
                continue
            dependency = (manifest.parent / entries[name]["path"] / "Cargo.toml").resolve(strict=True)
            if args.component in ("records", "tools"):
                dependency = cut / dependency.relative_to(Path.cwd())
            leaf = tomllib.loads(dependency.read_text())
            compile_leaf(name, dependency, (key.replace("-", "_") for key in leaf["dependencies"]))

    external = external_flags(key.replace("-", "_") for key in entries)
    path = (manifest.parent / component_package["lib"]["path"]).resolve()
    binary = work / "tests"
    name = component_package["package"]["name"]
    print(f"Qualifying {name} from {path}", flush=True)
    subprocess.run([*rustc, "--crate-name", name.replace("-", "_"),
                    "--test", *external, str(path), "-o", str(binary)], env=env, check=True)
    filters = ["--skip", "provisions_the_real_pinned_fleet_archive_when_requested"] if args.component == "adoption" and not args.real_fleet else []
    if args.component == "tools-report": filters = ["native_warm_setup"]
    subprocess.run([str(binary), *filters], env=env, check=True)
    if args.warm_receipt:
        if args.component != "tools-report":
            raise ValueError("Warm receipt probing requires the tools-report component")
        crate = name.replace("-", "_")
        archive = work / f"lib{crate}.rlib"
        subprocess.run([*rustc, "--crate-name", crate, "--crate-type=rlib", *external,
                        str(path), "-o", str(archive)], env=env, check=True)
        proof = work / "warm"
        native = Path(__file__).with_name("native-warm-go-tool-setup.rs")
        subprocess.run([*rustc, "--extern", f"{crate}={archive}", str(native),
                        "-o", str(proof)], env=env, check=True)
        subprocess.run([str(proof), str(Path.cwd()), *args.warm_receipt], env=env, check=True)
