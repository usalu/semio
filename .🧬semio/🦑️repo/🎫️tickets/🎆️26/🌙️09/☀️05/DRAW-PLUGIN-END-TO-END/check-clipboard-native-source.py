from pathlib import Path
import json,struct,subprocess
root=Path.cwd();ticket=Path(__file__).parent
lane=root/".cache/b/r/m/u/l/q90be4b/prototype/build"
host=lane/"semio-plugin-actor-host/b9b44565462eeed7"
if not host.exists():raise SystemExit("captured host build lane unavailable")
meta=json.loads((host/"fingerprint/lib-semio_plugin_actor_host.json").read_text())
wanted={x[1]:x[3] for x in meta["deps"] if x[1] in ("semio_framework_job","semio_framework_value")}
external={"semio_plugin_actor_host":host/"out/libsemio_plugin_actor_host-b9b44565462eeed7.rmeta"}
for f in lane.glob("*/**/fingerprint/lib-*"):
 if f.suffix:continue
 try:
  mark=struct.unpack("<Q",bytes.fromhex(f.read_text().strip()))[0]
  for name,digest in wanted.items():
   if mark==digest:
    out=f.parent.parent/"out";candidate=out/("lib"+name+"-"+out.parent.name+".rmeta")
    if candidate.exists():external[name]=candidate
 except (ValueError,OSError,struct.error):pass
if len(external)!=3:raise SystemExit("exact host dependency fingerprints unavailable")
output=ticket/"🗑️generated/clipboard-native-source.rmeta";output.parent.mkdir(exist_ok=True)
rustargs=["--edition=2021","--crate-name=clipboard_native_source","--crate-type=lib","--emit=metadata",str(ticket/"clipboard-native-source-witness.rs"),"-o",str(output)]
for name,path in external.items():rustargs += ["--extern",name+"="+str(path)]
for out in lane.glob("*/*/out"):rustargs += ["-L","dependency="+str(out)]
response=output.parent/"clipboard-native-source.args";response.write_text("\n".join(rustargs)+"\n")
args=["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustc","@"+str(response)]
raise SystemExit(subprocess.run(args).returncode)
