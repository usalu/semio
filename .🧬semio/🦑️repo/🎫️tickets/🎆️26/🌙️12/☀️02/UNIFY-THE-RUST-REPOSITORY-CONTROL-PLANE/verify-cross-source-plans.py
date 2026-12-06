"""🔭 Verify a released checkout and compare its frozen cross-platform Cargo plans."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib

sys.dont_write_bytecode = True
from cross_target_cache import unit_contract
from verify_platform_source import verify_platform_source

cut, seal, previous = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
routes = seal.parent
generated = routes.parent
current = verify_platform_source(cut, seal)
source = json.loads(seal.read_bytes())
original = json.loads((cut/".snapshot.json").read_bytes())["origin"]
manifest = next(cut.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli/📦*/🦀*rust/Cargo.toml"))
toolchain = Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
env = dict(os.environ, CARGO_HOME=str(generated/"cargo-home"), RUSTC=str(toolchain/"rustc"),
           RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="")
comparison = {"previous": previous.name, "current": cut.name, "source": current,
              "selectedMaterials": len(source["materials"]), "plans": {}}
for platform, target in (("linux", "aarch64-unknown-linux-musl"), ("windows", "x86_64-pc-windows-gnullvm")):
    command = [toolchain/"cargo", "-Z", "unstable-options", "build", "--unit-graph", "--manifest-path", manifest,
               "--bin", "repo", "--target", target, "--release", "--frozen"]
    plan = subprocess.check_output(command, cwd=Path(original).parent, env=env, timeout=90)
    units = json.loads(plan)["units"]
    old = json.loads((routes/f"{previous.name}-{platform}-unit-graph.json").read_bytes())["units"]
    local, registry, isolated = unit_contract(units, cut, tomllib.loads((cut/"Cargo.lock").read_text()))
    old_local, old_registry, old_isolated = unit_contract(old, previous, tomllib.loads((previous/"Cargo.lock").read_text()))
    (routes/f"{cut.name}-{platform}-unit-graph.json").write_bytes(plan)
    comparison["plans"][platform] = {
        "target": target, "units": len(units), "localPackages": len(local),
        "added": sorted(set(local)-set(old_local)), "removed": sorted(set(old_local)-set(local)),
        "sameRegistryUnits": registry == old_registry, "registryUnits": len(registry),
        "registryPackages": len({row[0]["pkg_id"] for row in registry}),
        "sourceIsolated": isolated, "previousSourceIsolated": old_isolated,
    }
if verify_platform_source(cut, seal) != current:
    raise ValueError("Held Source receipt changed during unit-graph comparison")
print(json.dumps(comparison, indent=2))
