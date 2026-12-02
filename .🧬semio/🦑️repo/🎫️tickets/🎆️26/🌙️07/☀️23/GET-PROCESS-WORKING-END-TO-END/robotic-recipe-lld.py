#!/usr/bin/env python3
"""🧪️ Link the focused workshop test with the pinned single-thread linker."""
import os
import pathlib
import subprocess
import sys

command = sys.argv[1:]
if "--test" in command and "--crate-name" in command and command[command.index("--crate-name") + 1] == "process3d_panels_workshop":
    libdir = pathlib.Path(subprocess.check_output([command[0], "--print", "target-libdir"], text=True).strip())
    linker = libdir.parent / "bin" / "rust-lld"
    if not linker.is_file():
        raise SystemExit(f"missing pinned linker: {linker}")
    os.environ["SDKROOT"] = "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"
    command += ["-Z", "unstable-options", "-Z", "threads=1", "-C", f"linker={linker}", "-C", "linker-flavor=darwin-lld", "-C", "link-arg=--threads=1"]
os.execvp(command[0], command)
