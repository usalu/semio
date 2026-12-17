"""Verify the Bun launcher selects the repository gate before a cached Bun."""

from pathlib import Path
import os
import subprocess
import tempfile


SHIMS = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🚪️shims").resolve()


def executable(path, lines):
    path.write_text("#!/bin/sh\n" + "\n".join(lines) + "\n", encoding="utf-8")
    path.chmod(0o700)


def posix_gate(scratch):
    with tempfile.TemporaryDirectory(dir=scratch, prefix="bun-gate-") as directory:
        root = Path(directory)
        (root / "package.json").write_text('{\n  "workspaces": [],\n  "packageManager": "bun@1.2.3"\n}\n', encoding="utf-8")
        (root / "project.json").write_text("{}\n", encoding="utf-8")
        pinned = root / ".cache/b/t/m/bun/pin/bun"
        pinned.parent.mkdir(parents=True)
        executable(pinned, ['if [ "$1" = --version ]; then printf "%s\\n" "1.2.3"; else printf "pinned\\n"; fi'])
        gate = root / "repo"
        executable(gate, ['printf "%s\\n" "$@"'])
        result = subprocess.run(
            ["/bin/sh", SHIMS / "bun", "test", "./space in file"],
            cwd=root, env={**os.environ, "PATH": "/usr/bin:/bin", "SEMIO_WORKSPACE_ROOT": str(root), "SEMIO_TOOL_REPO": str(gate)},
            capture_output=True, encoding="utf-8", timeout=10,
        )
        expected = ["tools", "exec", "--light", "bun", "--", "test", "./space in file"]
        assert result.returncode == 0 and result.stdout.splitlines() == expected, (result.stdout, result.stderr)
        cold = subprocess.run(
            ["/bin/sh", SHIMS / "bun"], cwd=root,
            env={**os.environ, "PATH": "/usr/bin:/bin", "SEMIO_WORKSPACE_ROOT": str(root), "SEMIO_TOOL_REPO": ""},
            capture_output=True, encoding="utf-8", timeout=10,
        )
        assert cold.returncode == 0 and cold.stdout == "pinned\n", (cold.stdout, cold.stderr)
        external = root / "external"
        external.mkdir()
        executable(external / "bun", ['printf "outside\n"'])
        outside = subprocess.run(
            ["/bin/sh", SHIMS / "bun"], cwd=root,
            env={**os.environ, "PATH": f"{external}:/usr/bin:/bin", "SEMIO_WORKSPACE_ROOT": "/", "SEMIO_TOOL_REPO": ""},
            capture_output=True, encoding="utf-8", timeout=10,
        )
        assert outside.returncode == 0 and outside.stdout == "outside\n", (outside.stdout, outside.stderr)


def windows_wiring():
    script = (SHIMS / "bun.cmd").read_text(encoding="utf-8")
    gate = script.index("repo.exe tools exec --light bun -- %*")
    cache = script.index("for /d %%d")
    assert gate < cache and "/dev/null" not in script
    assert "where repo.exe >nul 2>nul" in script
    cargo = (SHIMS / "cargo.cmd").read_text(encoding="utf-8").splitlines()
    compile = cargo.index(":compile")
    compiling_dispatch = next(line for line in cargo if line.startswith("for %%c "))
    assert compiling_dispatch.endswith("goto compile")
    assert cargo[compile + 1] == 'repo cargo "--store=%SEMIO_CARGO_STORE%" "--configuration=%SEMIO_BUILD_MODE%" -- %*'
    assert cargo[compile + 2] == "exit /b %ERRORLEVEL%"
    lookup = cargo.index("repo tools exec cargo -- %*")
    assert cargo[lookup + 1] == "exit /b %ERRORLEVEL%" and lookup < compile


def main():
    scratch = Path(__file__).parent / "🗑️generated"
    if os.name != "nt":
        posix_gate(scratch)
    windows_wiring()
    print("POSIX gate wins over a cached Bun. Windows gate ordering, NUL redirection, and top-level Cargo status forwarding match the launcher contract.")


if __name__ == "__main__":
    main()
