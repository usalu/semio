"""Compile the native fleet readiness fixture with the exact existing Rust renderer."""

import json
import os
import re
from pathlib import Path
import subprocess
import tempfile


def main():
    from argparse import ArgumentParser

    parser = ArgumentParser()
    parser.add_argument("archive", type=Path)
    parser.add_argument("--rustc", type=Path)
    parser.add_argument("--sdk", type=Path)
    options, linker = parser.parse_known_args()
    archive = options.archive.resolve(strict=True)
    env = dict(os.environ)
    if options.sdk:
        env["SDKROOT"] = str(options.sdk)
    wrapper = ["repo", "capacity", "run", "--memory=384", "--language=en", "--",
               "repo", "tools", "exec", "--light", "rustc", "--"]
    compiler = [str(options.rustc)] if options.rustc else wrapper
    metadata = archive.with_suffix(".rmeta")
    sidecar = metadata.with_suffix(".rmeta.semio-deps")
    if sidecar.exists():
        dependencies = json.loads(sidecar.read_text(encoding="utf-8"))
        crate_names = {f"lib{name}" for name, _ in dependencies["dependencies"]}
    else:
        output = subprocess.check_output(
            [*compiler, "-Zls=root", str(metadata)], env=env, encoding="utf-8",
        )
        crate_names = {f"lib{name}" for name in re.findall(r"^\d+ (\S+) hash ", output, re.MULTILINE)}
    lane = archive.parents[3]
    artifacts = {}
    paths = set()
    for out in lane.glob("*/*/out"):
        for entry in out.iterdir():
            if entry.suffix not in {".rmeta", ".rlib", ".dylib", ".so", ".dll"}:
                continue
            if entry.stem in crate_names:
                paths.add(entry.parent)
                artifacts[entry.name] = entry
            elif entry.name.startswith("libserde_derive-"):
                paths.add(entry.parent)
    externs = {"dashboard_archive": (archive, metadata)}
    for crate in ("serde", "serde_json", "semio_framework_filesystem_workspace", "semio_framework_schema_validator"):
        hashes = sorted(name for name in crate_names if name.startswith(f"lib{crate}-"))
        assert len(hashes) == 1, (crate, hashes)
        stem, = hashes
        externs[crate] = artifacts[f"{stem}.rlib"], artifacts[f"{stem}.rmeta"]
    root = Path(__file__).parent
    staging = root / "🗑️generated"
    staging.mkdir(exist_ok=True)
    env["CARGO_MANIFEST_DIR"] = str(
        Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔡️js-regex/📦️packages/🦀️rust").resolve()
    )
    with tempfile.TemporaryDirectory(dir=staging, prefix="ready-laws-") as directory:
        stage = Path(directory)
        for pair in externs.values():
            for artifact in pair:
                (stage / artifact.name).symlink_to(artifact)
        binary = stage / "fleet-readiness-laws"
        args = [*compiler, *linker, "--edition=2021", "--test",
                "-L", str(stage), *[value for path in sorted(paths) for value in ("-L", str(path))],
                *[value for crate, pair in externs.items() for artifact in pair
                  for value in ("--extern", f"{crate}={artifact}")],
                str(root / "fleet-readiness-probe.rs"), "-o", str(binary)]
        subprocess.run(args, env=env, check=True)
        subprocess.run([str(binary), "readiness::tests::", "--nocapture"], check=True)


if __name__ == "__main__":
    main()
