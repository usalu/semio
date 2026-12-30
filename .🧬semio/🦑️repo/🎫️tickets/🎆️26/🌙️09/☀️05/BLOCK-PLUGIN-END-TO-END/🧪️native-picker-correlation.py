from pathlib import Path
from tempfile import TemporaryDirectory
import json, os, shutil, subprocess
root=Path.cwd()/"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
p=next(root.rglob("📨️dispatch-app-switch/🦀️.rs")); s=p.read_text();i=s.index("fn command_operation_receipt");f=s[i:s.index("\n}",i)+2]
fixture=next(root.rglob("native-picker-correlation.json"));rows=json.loads(fixture.read_text()); cases=[]
for x in rows:
 c=x["correlation"]; loan=x["loan"]; exp=c is not None and c==loan
 operation="None" if c is None else f"Some(\"{c[0]}\")";generation="None" if c is None else f"Some(\"{c[1]}\")";cases.append(f"assert_eq!(command_operation_receipt({operation}, {generation}) == Some(({loan[0]}, {loan[1]})), {str(exp).lower()});")
program=f+"\nfn main(){"+"".join(cases)+"}"
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="native-picker-correlation-",dir=generated) as d:
 src=Path(d)/"main.rs";exe=Path(d)/("check.exe" if os.name=="nt" else "check");src.write_text(program);rustc=shutil.which("rustc") or str(next(Path.home().glob(".rustup/toolchains/*/bin/rustc")));subprocess.run([rustc,"--edition=2024",src,"-o",exe],check=True);subprocess.run([exe],check=True)
