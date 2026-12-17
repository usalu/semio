"""Build the exact native Cargo hold law and staged Cargo command with release dependencies."""

from argparse import ArgumentParser
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


RUSTC = ["repo", "tools", "exec", "--light", "rustc", "--"]
LIBRARY = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build")
HOLD = LIBRARY / "⌨️command/🦀️cargo/🛤️session/🪝️hooks/🤝️hold/🦀️.rs"
STAGE = LIBRARY / "🚉️land/🎭️stage-run/🔒️lock/🦀️.rs"
WORKSPACE = Path("🧰️framework/🔨️modules/📁️filesystem/📝️workspace/🦀️.rs")
STAGE_DEPS = (
    "semio_framework_filesystem_workspace",
    "semio_framework_hash",
    "semio_framework_physical_lock",
    "semio_framework_toml_syntax",
    "serde",
    "serde_json",
)


def native_archives(release, name):
    package = name.replace("_", "-") if name.startswith("semio_") else name
    choices = (release / package).glob(f"*/out/lib{name}-*.rmeta")
    return sorted(
        (path for path in choices
         if path.name.endswith(f"-{path.parents[1].name}.rmeta") and path.with_suffix(".rlib").is_file()),
        key=lambda path: (path.stat().st_mtime_ns, path.name),
    )


def stage_dependencies(release, compiler, env):
    archives = native_archives(release, "semio_framework_repo_stage_lock")
    if archives:
        names = STAGE_DEPS
        basis = archives[0]
    else:
        basis = native_archives(release, "semio_framework_repo_dashboard_fleet")[0]
        names = ("serde", "serde_json")
    header = subprocess.check_output([*compiler, "-Zls=root", basis], env=env, encoding="utf-8")
    dependencies = {
        name: re.findall(rf"^\d+ {name}-(\S+) hash ", header, re.MULTILINE)[0]
        for name in names
    }
    for name in STAGE_DEPS:
        if name not in dependencies:
            dependencies[name] = native_archives(release, name)[-1].parents[1].name
    return dependencies


def hold_probe(work):
    fixture = json.loads((HOLD.parent / "🧪️tests/🔣️.json").read_bytes())
    driver = work / "driver.rs"
    def boolean(value):
        return "true" if value else "false"
    lines = [f'#[path = "{HOLD.resolve()}"] mod hold;', "fn main() {"]
    for row in fixture["cases"]:
        arguments = ", ".join(boolean(row[key]) for key in ("requested", "diskFull", "compilerTemporary"))
        lines.append(f'    assert_eq!(hold::serve({arguments}), {boolean(row["hold"])}, "{row["name"]}");')
    lines.append("}")
    driver.write_text("\n".join(lines), encoding="utf-8")
    binary = work / "hold-probe"
    subprocess.run([*RUSTC, "--edition=2021", driver, "-o", binary], check=True)
    subprocess.run([binary], check=True)
    print(f'Rust matched {len(fixture["cases"])} held-capacity retry decisions')


def main():
    parser = ArgumentParser()
    parser.add_argument("release", type=Path)
    parser.add_argument("name", choices=("stage", "hold", "workspace"))
    parser.add_argument("--rustc", type=Path)
    parser.add_argument("--admitted", action="store_true")
    parser.add_argument("--sdk", type=Path)
    options, linker = parser.parse_known_args()
    name = options.name
    if name == "hold":
        with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated", prefix="hold-test-") as directory:
            hold_probe(Path(directory))
        return
    release = options.release.resolve(strict=True)
    compile = inspect = RUSTC
    env = dict(os.environ)
    if options.sdk:
        env["SDKROOT"] = str(options.sdk.resolve(strict=True))
    if options.rustc:
        rustc = options.rustc.resolve(strict=True)
        if options.admitted:
            if not env.get("SEMIO_HOST_CAPACITY_GRANT"):
                parser.error("--admitted requires a Repo capacity run grant")
            compile = inspect = [rustc]
        else:
            inspect = ["repo", "capacity", "run", "--memory=256", "--language=en", "--", rustc]
            compile = ["repo", "capacity", "run", "--memory=640", "--language=en", "--", rustc]
    if name == "stage":
        dependencies = stage_dependencies(release, inspect, env)
    else:
        dependencies = {crate: native_archives(release, crate)[-1].parents[1].name
                        for crate in ("semio_framework_hash", "serde_json")}
    with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated", prefix=f"{name}-test-") as directory:
        work = Path(directory)
        for out in release.glob("*/*/out"):
            for artifact in out.iterdir():
                if artifact.suffix not in {".rmeta", ".rlib", ".dylib", ".so", ".dll"}:
                    continue
                link = work / artifact.name
                if not link.exists():
                    link.symlink_to(artifact)
        def package_externs(selected):
            return [
                part for crate, fingerprint in selected.items()
                for suffix in ("rmeta", "rlib")
                for part in ("--extern", f"{crate}={work}/lib{crate}-{fingerprint}.{suffix}")
            ]

        if name == "stage":
            fresh_workspace = work / "libsemio_framework_filesystem_workspace-stage-current.rlib"
            hash_externs = package_externs({"semio_framework_hash": dependencies["semio_framework_hash"]})
            subprocess.run([
                *compile, "--edition=2021", "--crate-name", "semio_framework_filesystem_workspace",
                "--crate-type=rlib", "-L", f"dependency={work}", *hash_externs, WORKSPACE, "-o", fresh_workspace,
            ], env=env, check=True)
            dependencies.pop("semio_framework_filesystem_workspace")
            externs = [*package_externs(dependencies), "--extern", f"semio_framework_filesystem_workspace={fresh_workspace}"]
        else:
            externs = package_externs(dependencies)
        binary = work / f"{name}-tests"
        source = STAGE if name == "stage" else WORKSPACE
        subprocess.run([
            *compile, "--edition=2021", "--crate-name", f"repo_{name}_probe", "--test", *linker,
            "-L", f"dependency={work}", *externs, source, "-o", binary,
        ], env=env, check=True)
        env = dict(env, TMPDIR=directory, TEMP=directory, TMP=directory)
        selected = ["tree_publication_matches_the_shared_custody_vectors"] if name == "workspace" else []
        subprocess.run([binary, *selected, "--nocapture"], env=env, check=True)
        if name == "stage" and options.rustc:
            cargo = options.rustc.with_name("cargo.exe" if os.name == "nt" else "cargo").resolve(strict=True)
            env["SEMIO_STAGE_TEST_ROOT"] = directory
            env["SEMIO_STAGE_TEST_CARGO"] = str(cargo)
            subprocess.run([binary, "physical_command_passes_and_refuses_with_real_cargo", "--ignored", "--nocapture"],
                           env=env, check=True)
            policy = json.loads(Path("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🔣️.json").read_bytes())
            home = Path.home().resolve()
            mount = home / policy["directory"]
            if sys.platform in policy["platforms"] and mount.is_dir() and (home / policy["image"]).is_file() \
                    and mount.stat().st_dev != home.stat().st_dev and all(
                        (mount / marker["path"]).read_bytes() == marker["text"].encode() for marker in policy["markers"]
                        if (mount / marker["path"]).is_file()
                    ) and all((mount / marker["path"]).is_file() for marker in policy["markers"]):
                digest = hashlib.sha256(os.fsencode(Path.cwd().resolve())).hexdigest()[:4]
                env["SEMIO_STAGE_EXPECTED_VOLUME_PARENT"] = str(mount / policy["bases"] / digest)
                subprocess.run([binary, "default_stage_parent_matches_the_live_prepared_volume", "--ignored", "--nocapture"],
                               env=env, check=True)



if __name__ == "__main__":
    main()
