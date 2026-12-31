"""🪟 Run the WGPU integration suite in the shared low-memory Cargo lane."""
import os
import shutil
import subprocess
import sys
from pathlib import Path


def main():
    root = Path.cwd()
    warm = root / ".cache/b/r/m/u/l/lowpoly-current"
    rustup = shutil.which("rustup")
    if rustup is None:
        raise SystemExit("Rustup is unavailable")
    cargo, rustc, rustdoc = (
        subprocess.check_output([rustup, "which", tool], text=True).strip()
        for tool in ("cargo", "rustc", "rustdoc")
    )
    environment = {**os.environ,
        "CARGO_HOME": str(root / ".cache/b/r/m/cargo/home"),
        "CARGO_TARGET_DIR": str(warm / "t"),
        "CARGO_BUILD_BUILD_DIR": str(warm / "b"),
        "CARGO_INCREMENTAL": "0",
        "CARGO_PROFILE_DEV_DEBUG": "0",
        "CARGO_PROFILE_TEST_DEBUG": "0",
        "CARGO_BUILD_JOBS": "1",
        "RUSTC": rustc,
        "RUSTDOC": rustdoc,
        "RUSTC_WRAPPER": "",
        "RUSTC_WORKSPACE_WRAPPER": "",
        "CARGO_BUILD_RUSTC_WRAPPER": "",
        "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER": "",
        "RUSTFLAGS": "-Z threads=1",
    }
    package = "semio-renderer-wgpu-shell-tests-windows-1"
    if sys.argv[1:] == ["--check"]:
        packages = [
            package,
            "semio-renderer-wgpu-shell-tests-docs-1",
            "semio-renderer-wgpu-shell-tests-chrome-3",
        ]
        selection = [arg for package in packages for arg in ("--package", package)]
        return subprocess.run([cargo, "check", "--offline", "--jobs", "1", "--tests", *selection], env=environment).returncode
    tests = sys.argv[1:] or [
        "declared_app_and_plugin_commands_keep_their_typed_windowless_route",
        "app_file_commands_enter_the_shell_transfer_route",
        "shared_verbs_keep_the_window_action_and_app_command_routes",
        "worksheet_find_keeps_command_and_tool_owners",
    ]
    command = [cargo, "test", "--offline", "--jobs", "1", "--package", package, "--lib", "--", *tests]
    result = subprocess.run(command, env=environment)
    return result.returncode


if __name__ == "__main__":
    sys.exit(main())
