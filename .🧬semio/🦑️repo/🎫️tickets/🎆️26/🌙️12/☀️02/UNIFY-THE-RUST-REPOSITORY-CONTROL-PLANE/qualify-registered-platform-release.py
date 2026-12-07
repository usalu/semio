"""🔏 Build and exercise one target using the same held source as the macOS producer."""
from pathlib import Path
import json,os,subprocess,sys
sys.dont_write_bytecode=True
from verify_platform_source import verify_platform_source

q=Path(sys.argv[1]).resolve(strict=True)
platform=sys.argv[2]
target={"linux":"aarch64-unknown-linux-musl","windows":"x86_64-pc-windows-gnullvm"}[platform]
t=Path(__file__).resolve().parent
g=t/"🗑️generated"
r=g/"routes"
seal=r/(q.name+"-platform-placement.json")
subject=verify_platform_source(q,seal)
manifest=next(q.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli/📦*/🦀*/Cargo.toml"))
tool=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
env=dict(os.environ,CARGO_HOME=str(g/"cargo-home"),RUSTC=str(tool/"rustc"),RUSTC_WRAPPER="",RUSTC_WORKSPACE_WRAPPER="")
graph=r/(q.name+"-"+platform+"-unit-graph.json")
data=subprocess.check_output([tool/"cargo","-Z","unstable-options","build","--unit-graph","--manifest-path",manifest,"--bin","repo","--release","--target",target,"--frozen"],cwd=q.parent,env=env)
units=json.loads(data)["units"]
cli,=[u for u in units if u["target"]["name"]=="semio_framework_repo_cli" and u["target"]["kind"]==["lib"]]
assert any(e["extern_crate_name"]=="semio_framework_print_tectonic_custody" for e in cli["dependencies"])
graph.write_bytes(data)
print(json.dumps({"source":subject,"target":target,"units":len(units)}),flush=True)
subprocess.run([sys.executable,t/("qualify-"+platform+"-checkout.py"),q,seal],check=True)
assert verify_platform_source(q,seal)==subject
if platform=="windows":
    subprocess.run([sys.executable,t/"verify-windows-release-events.py",q,seal,graph],check=True)
else:
    frozen=r/(q.name+"-linux-subject.json")
    with (r/(q.name+"-linux-build-verified.json")).open("wb") as output:
        subprocess.run([sys.executable,t/"verify-linux-release-compile.py",seal,graph,r/(q.name+"-linux-build.log"),frozen],stdout=output,check=True)
    subprocess.run([sys.executable,t/"qualify-held-linux-public.py",frozen,seal,"--install"],check=True)
