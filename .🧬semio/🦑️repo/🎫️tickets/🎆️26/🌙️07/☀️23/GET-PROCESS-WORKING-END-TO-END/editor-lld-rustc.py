#!/usr/bin/env python3
"""🧪️ Use one linker thread for selected native acceptance tests."""
import os
import pathlib
import re
import subprocess
import sys
import tempfile

command = sys.argv[1:]
if sys.platform == "darwin":
    try:
        libdir = pathlib.Path(subprocess.check_output([command[0], "--print", "target-libdir"], text=True, stderr=subprocess.DEVNULL).strip())
        linker = libdir.parent / "bin" / "rust-lld"
    except (OSError, subprocess.CalledProcessError):
        linker = None
    if linker and linker.is_file():
        candidates = []
        if os.environ.get("SDKROOT"):
            candidates.append(pathlib.Path(os.environ["SDKROOT"]))
        try:
            candidates.append(pathlib.Path(subprocess.check_output(["xcrun", "--sdk", "macosx", "--show-sdk-path"], text=True, stderr=subprocess.DEVNULL).strip()))
        except (OSError, subprocess.CalledProcessError):
            pass
        for parent in dict.fromkeys(candidate.parent for candidate in candidates):
            candidates.extend(sorted(parent.glob("MacOSX*.sdk"), key=lambda p: [int(x) for x in re.findall(r"\d+", p.name)], reverse=True))
        generated = pathlib.Path(__file__).parent / "🗑️generated"
        generated.mkdir(exist_ok=True)
        seen = set()
        with tempfile.TemporaryDirectory(dir=generated, prefix="lld-sdk-") as temporary:
            source = pathlib.Path(temporary) / "smoke.rs"
            source.write_text("#[test] fn smoke() {}\n")
            for sdk in candidates:
                sdk = sdk.resolve()
                if sdk in seen or not sdk.is_dir():
                    continue
                seen.add(sdk)
                environment = os.environ | {"SDKROOT": str(sdk)}
                try:
                    result = subprocess.run([command[0], "-Z", "unstable-options", "--test", str(source), "-o", str(pathlib.Path(temporary) / "smoke"), "-C", f"linker={linker}", "-C", "linker-flavor=darwin-lld", "-C", "link-arg=--threads=1"], env=environment, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=30)
                except (OSError, subprocess.TimeoutExpired):
                    continue
                if result.returncode == 0:
                    os.environ["SDKROOT"] = str(sdk)
                    command += ["-Z", "unstable-options", "-Z", "threads=1", "-C", f"linker={linker}", "-C", "linker-flavor=darwin-lld", "-C", "link-arg=--threads=1"]
                    break
os.execvp(command[0], command)
