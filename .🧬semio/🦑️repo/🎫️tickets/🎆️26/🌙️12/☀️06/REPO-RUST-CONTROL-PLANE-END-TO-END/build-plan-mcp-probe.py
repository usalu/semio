"""Build the exact MCP wire, policy compiler and server against pinned cached dependencies."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib

TOOL = ["repo", "tools", "exec", "--light", "rustc", "--"]
MODULES = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules").absolute()
MCP = MODULES / "🔌️mcp"


def compile_rust(source, output, edition="2021", arguments=(), env=None):
    command = [*TOOL, "--edition", edition, str(source), "-o", str(output), *arguments]
    subprocess.run(command, env=env, check=True)


def cargo_version(crate):
    lock = tomllib.loads(Path("Cargo.lock").read_text(encoding="utf-8"))
    version, = [item["version"] for item in lock["package"] if item["name"] == crate]
    return version


def registry_source(folder, crate):
    source, = folder.glob(f"*/{crate}-{cargo_version(crate)}")
    return source / "src/lib.rs"


def stage_artifacts(root, directory):
    artifacts = {}
    for folder in root.glob("*/*/out"):
        for artifact in folder.iterdir():
            if artifact.suffix in {".rmeta", ".rlib", ".dylib", ".so", ".dll"}:
                artifacts[artifact.name] = artifact
    def select(crate, match=None):
        metadata = [
            artifact for name, artifact in artifacts.items()
            if name.startswith(f"lib{crate}-") and name.endswith(".rmeta")
            and artifact.with_suffix(".rlib").is_file()
        ]
        for artifact in sorted(metadata):
            data = json.loads(artifact.with_suffix(".rmeta.semio-deps").read_bytes())
            if match is None or any(name == match for name, _ in data["dependencies"]):
                return artifact, data
        raise RuntimeError(f"No compatible cached {crate} artifact matching {match}")
    serde_json, serde_json_deps = select("serde_json")
    core = next(name for name, _ in serde_json_deps["dependencies"] if name.startswith("serde_core-"))
    serde, serde_deps = select("serde", core)
    hash_crate, hash_deps = select("semio_framework_hash")
    for artifact, deps in ((serde_json, serde_json_deps), (serde, serde_deps), (hash_crate, hash_deps)):
        names = {artifact.stem, *(f"lib{name}" for name, _ in deps["dependencies"])}
        for name, file in artifacts.items():
            dest = directory / name
            if file.stem in names and not dest.exists():
                shutil.copyfile(file, dest)
    return {
        "serde_json": directory / serde_json.with_suffix(".rlib").name,
        "serde": directory / serde.with_suffix(".rlib").name,
        "semio_framework_hash": directory / hash_crate.with_suffix(".rlib").name,
    }


def main():
    staging = Path(__file__).parent / "🗑️generated"
    registry = Path.home() / ".cargo/registry/src"
    output = Path(sys.argv[2]).absolute()
    with tempfile.TemporaryDirectory(dir=staging, prefix="mcp-plan-") as target:
        path = Path(target)
        deps = stage_artifacts(Path(sys.argv[1]), path)
        search = ["-L", f"dependency={path}"]
        crate = lambda name: ["--crate-name", name, "--crate-type=rlib"]
        def extern(name, artifact):
            meta = artifact.with_suffix(".rmeta")
            explicit = (["--extern", f"{name}={meta}"] if meta.is_file() else [])
            return [*explicit, "--extern", f"{name}={artifact}"]
        features = lambda *names: [item for name in names for item in ("--cfg", f'feature="{name}"')]
        syntax = path / "libregex_syntax.rlib"
        regex = path / "libregex_automata.rlib"
        compile_rust(registry_source(registry, "regex-syntax"), syntax, arguments=[
            *crate("regex_syntax"), *features("std", "unicode"),
        ])
        compile_rust(registry_source(registry, "regex-automata"), regex, arguments=[
            *crate("regex_automata"), *features("std", "alloc", "syntax", "dfa-build", "dfa-search", "nfa-thompson"),
            *extern("regex_syntax", syntax),
        ])

        catalogue_src = path / "catalogue.rs"
        document = MODULES / "📚️library/🏗️build/⚙️operations/🗜️runtime/🔣️.json"
        catalogue_src.write_text(f'pub const JSON: &str = include_str!(r#"{document}"#);\n', encoding="utf-8")
        deps["semio_framework_repo_build_catalogue"] = path / "libsemio_framework_repo_build_catalogue.rlib"
        compile_rust(catalogue_src, deps["semio_framework_repo_build_catalogue"], arguments=crate("semio_framework_repo_build_catalogue"))

        builder = path / "build-patterns"
        compile_rust(MCP / "📦️packages/🦀️rust/build.rs", builder, arguments=[
            *search, *extern("regex_automata", regex),
            *extern("serde_json", deps["serde_json"]),
            *extern("semio_framework_repo_build_catalogue", deps["semio_framework_repo_build_catalogue"]),
        ])
        env = dict(os.environ, OUT_DIR=str(path))
        subprocess.run([builder], env=env, check=True)

        wire = path / "libsemio_framework_repo_mcp_wire.rlib"
        compile_rust(MCP / "🪢️wire/🦀️.rs", wire, arguments=[
            *search, *crate("semio_framework_repo_mcp_wire"),
            *(part for name in ("serde", "serde_json", "semio_framework_hash") for part in extern(name, deps[name])),
        ])
        deps["semio_framework_repo_mcp_wire"] = wire
        mcp = [*search, "--crate-name", "semio_framework_repo_mcp",
               *(part for name, artifact in deps.items() for part in extern(name, artifact))]
        tests = path / "mcp-tests"
        compile_rust(MCP / "🦀️.rs", tests, arguments=[*mcp, "--test"], env=env)
        subprocess.run([tests, "build_surface::", "--nocapture"], check=True)
        lib = path / "libsemio_framework_repo_mcp.rlib"
        compile_rust(MCP / "🦀️.rs", lib, arguments=[*mcp, "--crate-type=rlib"], env=env)
        runner = path / "mcp-shim"
        compile_rust(Path(__file__).with_suffix(".rs"), runner, arguments=[
            *search, *extern("semio_framework_repo_mcp", lib),
        ])
        with output.open("w", encoding="utf-8") as capture:
            subprocess.run([sys.executable, Path(__file__).with_name("build-plan-mcp-e2e.py"), runner, "--fixture-runner"], stdout=capture, check=True)
        print(f"MCP wire output saved to {output}")


if __name__ == "__main__":
    main()
