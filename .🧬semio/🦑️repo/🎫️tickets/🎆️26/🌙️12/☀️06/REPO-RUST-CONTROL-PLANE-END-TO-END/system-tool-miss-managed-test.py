"""🛠️ Run the native system-tool refusal tests against an existing managed compiler lane."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import tomllib

source, release, basis = (Path(arg).resolve(strict=True) for arg in sys.argv[1:4])
check_cli = sys.argv[4:] == ["--check-cli"]
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
rustc = toolchain / "bin/rustc"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
root = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(dir=root, prefix="tm-") as directory:
    work = Path(directory).resolve()
    for artifact in release.glob("*/*/out/*"):
        if artifact.suffix in (".rlib", ".rmeta", ".dylib", ".so", ".dll"):
            link = work / artifact.name
            if not link.exists():
                link.symlink_to(artifact)
    env = {**os.environ, "SDKROOT": "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk",
           "TMPDIR": str(work), "TMP": str(work), "TEMP": str(work)}
    metadata = subprocess.check_output([rustc, "-Zls=root", basis], text=True, env=env)
    if check_cli:
        manifest = source.parents[3] / "📦️packages/🦀️rust/Cargo.toml"
        package = tomllib.loads(manifest.read_text())
        output, = basis.parents[2].glob("*/out/build-verbs.rs")
        inputs = {**package["dependencies"], **package["target"]["cfg(unix)"]["dependencies"]}
        env.update(OUT_DIR=str(output.parent), CARGO_MANIFEST_DIR=str(manifest.parent),
                   CARGO_PKG_VERSION=package["package"]["version"], CARGO_PKG_NAME=package["package"]["name"])
        flags = []
        for alias, dependency in inputs.items():
            crate = dependency.get("package", alias).replace("-", "_")
            identities = set(re.findall(rf"^\d+ {crate}-(\S+) hash ", metadata, re.MULTILINE))
            if not identities:
                continue
            identity, = identities
            archive = work / f"lib{crate}-{identity}.rmeta"
            if not archive.is_file():
                archive = work / f"lib{crate}-{identity}.dylib"
            flags.extend(("--extern", f"{alias.replace('-', '_')}={archive.resolve(strict=True)}"))
        library = (manifest.parent / package["lib"]["path"]).resolve(strict=True)
        subprocess.run([rustc, "--edition=2021", "--crate-name", "semio_framework_repo_cli", "--crate-type=rlib",
                        "--emit=metadata", "-Copt-level=3", "-Cdebug-assertions=no",
                        "-L", f"dependency={work}", *flags, library, "-o", work / "repo-cli.rmeta"], env=env, check=True)
        print("Release-mode repository CLI metadata compiled against the managed lane")
        raise SystemExit(0)
    flags = []
    for crate in ("serde_json", "semio_framework_hash", "semio_framework_tool_registry"):
        identity, = set(re.findall(rf"^\d+ {crate}-(\S+) hash ", metadata, re.MULTILINE))
        for extension in (".rmeta", ".rlib"):
            artifact = (work / f"lib{crate}-{identity}{extension}").resolve(strict=True)
            flags.extend(("--extern", f"{crate}={artifact}"))
    harness = work / "harness.rs"
    harness.write_text(f'#[path = "{source}"]\nmod missing;\n', encoding="utf-8")
    binary = work / "tests"
    subprocess.run([rustc, "--edition=2021", "-Zunstable-options", "-Clinker-flavor=darwin-lld",
                    f"-Clinker={linker}", "-L", f"dependency={work}", "--test", *flags, harness,
                    "-o", binary], env=env, check=True)
    subprocess.run([binary, "--exact", "missing::tests::recognized_system_misses_match_the_portable_registry_vectors"], env=env, check=True)
