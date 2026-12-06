"""Verify the sealed compiler used by the public Cargo entry point."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
routes = ticket / "🗑️generated/routes"
label, seal = sys.argv[1:] if len(sys.argv)>1 else ("registered-wrapper-cargo","live-compiler-wrapper-seal.log")
expected = json.loads((routes / seal).read_bytes())["digest"]
area = root / ".cache/l"
area.mkdir(exist_ok=True, parents=True)
with tempfile.TemporaryDirectory(dir=area, prefix="wrapper-proof-") as work:
    crate = Path(work)
    receipt = crate / "observed"
    (crate / "Cargo.toml").write_text('cargo-features=["trim-paths"]\n[workspace]\n[package]\nname="repo_wrapper_witness"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (crate / "lib.rs").write_text("pub fn witness() -> u8 { 49 }\n")
    (crate / "build.rs").write_text('fn main(){std::fs::write(std::env::var_os("REPO_WRAPPER_WITNESS").unwrap(),std::env::var("RUSTC_WRAPPER").unwrap()).unwrap();}\n')
    env = dict(os.environ, SEMIO_SOURCE_SNAPSHOT_MODE="off", SEMIO_OFFLOAD="never", REPO_WRAPPER_WITNESS=str(receipt))
    with (routes / (label + ".log")).open("wb") as stream:
        result = subprocess.run(["repo","--repo",str(root),"--lang=en","cargo","--store=shared","--configuration=prototype","--","build","--offline","--manifest-path","Cargo.toml"], cwd=crate, env=env, stdout=stream, stderr=subprocess.STDOUT)
    wrapper = Path(receipt.read_text()).name if receipt.exists() else None
    outcome = {"cargoStatus":result.returncode,"observedWrapper":wrapper,"expectedDigest":expected,"matched":wrapper==f"rustc-wrapper-{expected}"}
    print(json.dumps(outcome),flush=True)
    sys.exit(0 if result.returncode==0 and outcome["matched"] else 1)
