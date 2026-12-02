"""🧪️ Replays the Process editor test crate's logged Cargo invocation with one compiler thread."""

import argparse
import os
from pathlib import Path
import shlex
import subprocess
import sys


CRATE = "semio_s_artifact_process_process3d_editor"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path)
    parser.add_argument("rustc", type=Path)
    parser.add_argument("workspace", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--filter", default="unit_tests::production_envelope")
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--darwin-sdk", type=Path)
    arguments = parser.parse_args()

    marker = "process didn't exit successfully: `"
    commands = [
        row.split(marker, 1)[1].rsplit("`", 1)[0]
        for row in arguments.log.read_text().splitlines()
        if marker in row and f"--crate-name {CRATE} " in row
    ]
    if not commands:
        parser.error("no failed editor test compilation in the Cargo log")
    command = shlex.split(commands[-1])
    if command[1:3] != ["--crate-name", CRATE] or "--test" not in command:
        parser.error("the logged command is not the Process editor unit test compilation")
    source_parts = Path(command[4]).parts
    manifest_dir = arguments.workspace.joinpath(*source_parts[:source_parts.index("..")]).resolve()
    manifest = manifest_dir / "Cargo.toml"
    if not manifest.is_file():
        parser.error(f"the logged package manifest is missing: {manifest}")
    environment = os.environ | {
        "CARGO_MANIFEST_DIR": str(manifest_dir),
        "CARGO_MANIFEST_PATH": str(manifest),
    }
    for index, option in enumerate(command[:-1]):
        if option == "--extern" and not Path(command[index + 1].split("=", 1)[1]).is_file():
            parser.error(f"the logged dependency is missing: {command[index + 1]}")

    command[0] = str(arguments.rustc.resolve())
    command[command.index("threads=0")] = "threads=1"
    command[command.index("--out-dir") + 1] = str(arguments.output.resolve())
    if arguments.darwin_sdk is not None:
        if sys.platform != "darwin" or not arguments.darwin_sdk.is_dir():
            parser.error("--darwin-sdk requires an installed Darwin SDK on macOS")
        target_library = Path(subprocess.check_output([command[0], "--print", "target-libdir"], text=True).strip())
        linker = target_library.parent / "bin" / "rust-lld"
        if not linker.is_file():
            parser.error(f"the pinned toolchain's LLD is missing: {linker}")
        environment["SDKROOT"] = str(arguments.darwin_sdk.resolve())
        command.extend(["-Z", "unstable-options", "-C", f"linker={linker}", "-C", "linker-flavor=darwin-lld", "-C", "link-arg=--threads=1"])
    suffix = next(option.split("=", 1)[1] for option in command if option.startswith("extra-filename="))
    executable = arguments.output.resolve() / (CRATE + suffix + (".exe" if os.name == "nt" else ""))
    print(f"Process editor unit tests will use one rustc thread and write {executable}", flush=True)
    if arguments.dry_run:
        return 0

    arguments.output.mkdir(parents=True, exist_ok=True)
    compile_result = subprocess.run(command, cwd=arguments.workspace, env=environment)
    if compile_result.returncode:
        return compile_result.returncode
    return subprocess.run(
        [executable, "--test-threads=1", arguments.filter],
        cwd=arguments.workspace,
        env=environment,
    ).returncode


if __name__ == "__main__":
    raise SystemExit(main())
