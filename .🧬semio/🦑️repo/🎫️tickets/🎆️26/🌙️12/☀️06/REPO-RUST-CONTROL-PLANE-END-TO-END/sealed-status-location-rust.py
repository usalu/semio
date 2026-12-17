"""🔬 Runs the native sealed status module and its tests against retained Rust archives."""
from pathlib import Path
import json
import os
import runpy
import subprocess
import sys
import tempfile

TICKET = Path(__file__).parent
SUPPORT = runpy.run_path(str(TICKET / "doctor-attachment-lease-probe.py"))
SOURCE = SUPPORT["LIBRARY"] / "🏗️build/🏛️sealed/📊️status/🦀️.rs"


def main():
    release = Path(sys.argv[1]).resolve(strict=True)
    compiler = Path(sys.argv[2]).resolve(strict=True)
    rustc = ["repo","capacity","run","--memory=768","--jobs=1","--language=en","--",compiler]
    fleet = SUPPORT["library_path"](release, "semio_framework_repo_dashboard_fleet")
    basis = json.loads(fleet.with_suffix(".rmeta.semio-deps").read_text())
    identities = {stem.rsplit("-", 1)[0]: stem for stem, _ in basis["dependencies"]}
    metadata = {name: next(release.glob(f"*/*/out/lib{identities[name]}.rmeta"))
                for name in ("semio_framework_hash", "serde_json")}
    metadata["semio_framework_repo_dashboard_fleet"] = fleet
    available = {path.stem.removeprefix("lib"): path.parent
                 for ext in ("rmeta","dylib","so","dll") for path in release.glob(f"*/*/out/*.{ext}")}
    directories = {path.parent for path in metadata.values()}
    for path in metadata.values():
        manifest = json.loads(path.with_suffix(".rmeta.semio-deps").read_text())
        directories.update(available[name] for name, _ in manifest["dependencies"] if name in available)
    with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated", prefix="bsl-") as directory:
        binary = Path(directory) / ("status.exe" if os.name == "nt" else "status")
        cmd = [*rustc, "--edition=2021", "--crate-name=semio_framework_repo_sealed_status",
               "--test", SOURCE, "-o", binary]
        cmd += [f"-Ldependency={path}" for path in sorted(directories)]
        cmd += [f"--extern={name}={kind}" for name, path in metadata.items()
                for kind in (path, path.with_suffix(".rlib"))]
        env = {**os.environ, "TMPDIR":directory,"TEMP":directory,"TMP":directory}
        if sys.platform == "darwin":
            linker, sdk = (Path(arg).resolve(strict=True) for arg in sys.argv[3:5])
            env["SDKROOT"] = str(sdk)
            cmd += ["-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}", f"-Lnative={sdk / 'usr/lib'}"]
        subprocess.run(cmd, check=True, env=env)
        subprocess.run([binary, "--nocapture"], check=True, env=env)


if __name__ == "__main__":
    main()
