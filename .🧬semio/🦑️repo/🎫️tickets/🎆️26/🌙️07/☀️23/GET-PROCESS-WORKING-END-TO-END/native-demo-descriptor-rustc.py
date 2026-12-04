#!/usr/bin/env python3
"""🧪 Link only the Demonstrator descriptor test with in-link debug and local-symbol stripping."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

TICKET = Path(__file__).resolve().parent


def selected(command, package):
    return sys.platform == "darwin" and package == "semio-hub-demonstrator-component" and "--test" in command and any(command[i:i + 2] == ["--crate-name", "semio_hub_demonstrator_component"] for i in range(len(command) - 1))


def root_flags():
    return ["-C", "strip=none", "-C", "link-arg=-S", "-C", "link-arg=-x"]


def compatible(command):
    try:
        libdir = Path(subprocess.check_output([command[0], "--print", "target-libdir"], text=True, stderr=subprocess.DEVNULL).strip())
        linker = libdir.parent / "bin" / "rust-lld"
    except (OSError, subprocess.CalledProcessError):
        return None
    if not linker.is_file():
        return None
    candidates = [Path(os.environ["SDKROOT"])] if os.environ.get("SDKROOT") else []
    try:
        candidates.append(Path(subprocess.check_output(["xcrun", "--sdk", "macosx", "--show-sdk-path"], text=True, stderr=subprocess.DEVNULL).strip()))
    except (OSError, subprocess.CalledProcessError):
        pass
    for parent in dict.fromkeys(candidate.parent for candidate in candidates):
        candidates.extend(sorted(parent.glob("MacOSX*.sdk"), key=lambda path: [int(x) for x in re.findall(r"\d+", path.name)], reverse=True))
    seen = set()
    with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated", prefix="demo-link-sdk-") as temporary:
        source = Path(temporary) / "smoke.rs"
        source.write_text("#[test] fn smoke() {}\n")
        for sdk in candidates:
            sdk = sdk.resolve()
            if sdk in seen or not sdk.is_dir():
                continue
            seen.add(sdk)
            flags = ["-Z", "unstable-options", "-Z", "threads=1", "-C", f"linker={linker}", "-C", "linker-flavor=darwin-lld", "-C", "link-arg=--threads=1", *root_flags()]
            try:
                result = subprocess.run([command[0], "--test", str(source), "-o", str(Path(temporary) / "smoke"), *flags], env=os.environ | {"SDKROOT": str(sdk)}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=30)
            except (OSError, subprocess.TimeoutExpired):
                continue
            if result.returncode == 0:
                return sdk, flags
    return None


def main(command):
    if selected(command, os.environ.get("CARGO_PKG_NAME", "")):
        resolved = compatible(command)
        if resolved:
            sdk, flags = resolved
            os.environ["SDKROOT"] = str(sdk)
            os.execvp(command[0], [*command, *flags])
    os.execv(str(TICKET / "native-acceptance-rustc.sh"), [str(TICKET / "native-acceptance-rustc.sh"), *command])


if __name__ == "__main__":
    main(sys.argv[1:])
