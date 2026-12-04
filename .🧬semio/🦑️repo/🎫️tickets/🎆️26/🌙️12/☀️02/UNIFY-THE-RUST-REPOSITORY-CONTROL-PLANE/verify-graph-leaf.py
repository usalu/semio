"""Compile the production graph crate tests against the optimized repository dependencies."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tomllib

workspace = Path.cwd()
ticket = Path(__file__).resolve().parent
cache = ticket / "🗑️generated/optimized/release/deps"
manifest = next(workspace.glob("🧰️framework/*products/*repo/*modules/*library/*build/*graph/*rust/*packages/*rust/Cargo.toml"))
package = tomllib.loads(manifest.read_text())
output = ticket / "🗑️generated/graph-leaf-tests"
args = ["rustc", "--crate-name", "graph_tests", "--test", "--edition=2021", "-L", f"dependency={cache}"]
fingerprints = cache.parent/".fingerprint"
record = max(fingerprints.glob(package["package"]["name"]+"-*/lib-*.json"), key=lambda path: path.stat().st_mtime_ns)
for _, name, _, digest in json.loads(record.read_text())["deps"]:
    marker = next(path for path in fingerprints.glob("*/lib-"+name)
                  if int.from_bytes(bytes.fromhex(path.read_text()), "little") == digest)
    library = cache/("lib"+name+"-"+marker.parent.name.rsplit("-", 1)[1]+".rlib")
    args.extend(["--extern", f"{name}={library}"])
env = {**os.environ, "CARGO_MANIFEST_DIR": str(manifest.parent), "CARGO_PKG_VERSION": package["package"]["version"]}
subprocess.run([*args, manifest.parent/package["lib"]["path"], "-o", output], check=True, env=env)
subprocess.run([output], cwd=manifest.parent, check=True, timeout=90)
if "--channel" in sys.argv:
    directory = output.parent
    library = directory/"libgraph_channel.rlib"
    worker = directory/("graph-channel.exe" if os.name == "nt" else "graph-channel")
    source = directory/"graph-channel.rs"
    source.write_text("fn main(){let args=std::env::args_os().skip(1).collect::<Vec<_>>();std::process::exit(graph_channel::worker::try_run(&args,&||false).unwrap_or(2));}")
    args[args.index("--test")] = "--crate-type=rlib"
    args[args.index("graph_tests")] = "graph_channel"
    subprocess.run([*args,manifest.parent/package["lib"]["path"],"-o",library],check=True,env=env)
    subprocess.run(["rustc","--crate-name","channel_main","--edition=2021",source,"--extern",f"graph_channel={library}","-L",f"dependency={cache}","-o",worker],check=True)
    suite = next(workspace.glob("🧰️framework/*products/*repo/*modules/*library/*build/*graph/*projection/*tests/🟦️.ts"))
    subprocess.run([sys.argv[sys.argv.index("--channel")+1],"tools","exec","--light","bun","--","test",suite],
                   cwd=workspace,env={**env,"SEMIO_TEST_GRAPH_WORKER":str(worker)},check=True,timeout=90)
