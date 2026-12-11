import os
from pathlib import Path
from shutil import which


def witness_compiler(command):
    """🔧 Locate a Rust compiler for the ticket's standalone witnesses."""
    if command:
        return command
    executable = "rustc.exe" if os.name == "nt" else "rustc"
    store = Path(os.environ.get("RUSTUP_HOME", Path.home() / ".rustup")) / "toolchains"
    stable = sorted(store.glob(f"stable-*/bin/{executable}"))
    if stable:
        return [str(stable[0])]
    installed = which(executable)
    if installed:
        return [installed]
    return ["repo", "tools", "exec", "--light", "rustup", "--", "run", "stable", "rustc"]
