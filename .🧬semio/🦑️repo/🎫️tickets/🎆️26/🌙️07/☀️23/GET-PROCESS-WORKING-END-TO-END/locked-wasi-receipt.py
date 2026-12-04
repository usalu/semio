"""🧾 Bind a verified locked WASI graph to the exact Cargo build inputs."""

import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from importlib.machinery import SourceFileLoader

verify = SourceFileLoader("verify_locked_wasi_graph", str(Path(__file__).with_name("verify-locked-wasi-graph.py"))).load_module()


def main():
    mode, lane, graph_name, workspace_name, digest, *args = sys.argv[1:]
    workspace = Path(workspace_name).resolve(strict=True)
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", digest):
        raise ValueError("A source snapshot digest is required")
    normalized = []
    for arg in args:
        if arg.startswith("--target=") or arg.startswith("--profile="):
            normalized.extend(arg.split("=", 1))
        else:
            normalized.append(arg)
    if "--locked" not in normalized or normalized.count("--target") != 1 or normalized.count("--profile") != 1:
        raise ValueError("Expected one locked WASI target and profile")
    if normalized[normalized.index("--target") + 1] != "wasm32-wasip2" or normalized[normalized.index("--profile") + 1] != "wasm-prototype":
        raise ValueError("Unexpected WASI target or profile")
    cargo = str(Path.home() / ".cargo/bin/cargo")
    rustc = os.environ.get("RUSTC") or os.environ.get("CARGO_BUILD_RUSTC") or "rustc"
    compiler_keys = {"CARGO_HOME", "CARGO_BUILD_TARGET", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS",
                     "CARGO_BUILD_RUSTC", "RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "RUSTUP_TOOLCHAIN"}
    compiler_environment = {key: value for key, value in os.environ.items()
                            if key in compiler_keys or key.startswith(("CARGO_PROFILE_", "CARGO_TARGET_WASM32_WASIP2_"))}
    identity = {"version": 1, "lane": lane, "workspace": str(workspace), "source": digest,
                "arguments": normalized, "cargo": cargo,
                "cargoVersion": subprocess.check_output([cargo, "-vV"], cwd=workspace, text=True),
                "rustc": rustc, "rustcVersion": subprocess.check_output([rustc, "-vV"], cwd=workspace, text=True),
                "compilerEnvironmentSha256": hashlib.sha256(json.dumps(compiler_environment, sort_keys=True).encode()).hexdigest()}
    graph = Path(graph_name)
    receipt = graph.with_suffix(".receipt.json")

    def verified(data):
        verify.validate(json.loads(data), lane)
        return {**identity, "graphSha256": hashlib.sha256(data).hexdigest()}

    def matches():
        try:
            return json.loads(receipt.read_text()) == verified(graph.read_bytes())
        except (OSError, ValueError, KeyError, TypeError, IndexError, AttributeError):
            return False

    if mode == "check":
        return 0 if matches() else 1
    if mode != "publish":
        raise ValueError("Unknown graph receipt operation")
    data = subprocess.check_output([cargo, "rustc", "--lib", "-Z", "unstable-options", "--unit-graph", *args], cwd=workspace)
    record = verified(data)
    for path, content in ((graph, data), (receipt, json.dumps(record, sort_keys=True).encode())):
        fd, temporary = tempfile.mkstemp(prefix=path.name + ".", dir=path.parent)
        try:
            with os.fdopen(fd, "wb") as output:
                output.write(content)
            os.replace(temporary, path)
        finally:
            if os.path.exists(temporary):
                os.unlink(temporary)
    if not matches():
        raise ValueError("Graph receipt changed during publication")
    print(f"Verified locked {lane} WASI graph")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, TypeError, IndexError, AttributeError, subprocess.CalledProcessError) as error:
        sys.exit(f"Locked WASI graph rejected: {error}")
