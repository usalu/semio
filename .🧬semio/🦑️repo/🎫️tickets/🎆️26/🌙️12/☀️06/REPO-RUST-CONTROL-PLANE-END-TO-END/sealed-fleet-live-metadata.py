import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib

archives = Path(sys.argv[1]).resolve()
rustc = Path(sys.argv[2]).resolve()
sources = [Path(arg).resolve() for arg in sys.argv[3:]]
artifacts = Path(__file__).parent / "🗑️generated"
folders = sorted(archives.glob("*/*/out"))
exact = {}
for path in archives.glob("*/*/out/*.rmeta.semio-deps"):
    meta = path.with_suffix("")
    name = meta.stem.removeprefix("lib").rpartition("-")[0]
    svh = json.loads(path.read_text())["svh"]
    stat = meta.stat()
    exact.setdefault((name, svh), {}).setdefault((stat.st_dev, stat.st_ino), meta)

with tempfile.TemporaryDirectory(prefix="live-rust-meta-", dir=artifacts) as tmp:
    scratch = Path(tmp)
    base = [str(rustc), "--crate-type=rlib", "--emit=metadata", "-L", f"dependency={scratch}"]
    for folder in folders:
        base.extend(("-L", f"dependency={folder}"))
    current = {}
    for source in sources:
        manifest = source / "📦️packages/🦀️rust/Cargo.toml"
        spec = tomllib.loads(manifest.read_text())
        package = spec["package"]["name"]
        edition = spec["package"].get("edition", "2015")
        if isinstance(edition, dict):
            workspace = manifest.parent / spec["package"]["workspace"] / "Cargo.toml"
            edition = tomllib.loads(workspace.read_text())["workspace"]["package"]["edition"]
        crate = package.replace("-", "_")
        owner, = archives.glob(f"{package}/*/out")
        sidecar = owner / f"lib{crate}-{owner.parent.name}.rmeta.semio-deps"
        dependencies = dict(json.loads(sidecar.read_text())["dependencies"])
        external = []
        for alias, configuration in spec["dependencies"].items():
            dependency = (configuration.get("package", alias) if isinstance(configuration,dict) else alias).replace("-", "_")
            if dependency in current:
                path = current[dependency]
            else:
                ids = {svh for stem, svh in dependencies.items() if stem.rpartition("-")[0] == dependency}
                if len(ids) != 1:
                    raise RuntimeError(f"No unique identity for {dependency} in {package}: {ids}")
                svh, = ids
                candidates = exact.get((dependency, svh), {})
                if len(candidates) != 1:
                    raise RuntimeError(f"No unique retained artifact for {dependency}: {list(candidates.values())}")
                path, = candidates.values()
            external.append(f"--extern={alias.replace('-', '_')}={path}")
        output = scratch / f"lib{crate}.rmeta"
        input_file = (manifest.parent / spec["lib"]["path"]).resolve()
        result = subprocess.run([*base, f"--edition={edition}", "--crate-name", crate, "-Cmetadata=live_sealed_status", *external,
                                 str(input_file), "-o", str(output)],
                                env=dict(os.environ,CARGO_PKG_NAME=package,CARGO_MANIFEST_DIR=str(manifest.parent)))
        if result.returncode:
            sys.exit(result.returncode)
        current[crate] = output
        print(json.dumps({"crate":crate,"directDependencies":len(external),"metadataCompiled":True}),flush=True)
