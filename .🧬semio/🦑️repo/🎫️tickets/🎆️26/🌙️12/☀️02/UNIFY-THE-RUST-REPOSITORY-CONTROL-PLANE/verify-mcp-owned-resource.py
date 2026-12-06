"""📦 Check resource wire identity and retained payload allocations on both Rust libraries."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tomllib

ticket=Path(__file__).resolve().parent
workspace=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
generated=ticket/"🗑️generated"
deps=generated/"entry/debug/deps"
baseline=next((generated/"resource-owned-baseline").glob("libsemio_framework_repo_mcp-*.rlib"))
candidate=deps/baseline.name
def digest(path):
    with path.open("rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()
assert digest(baseline)!=digest(candidate)
channel=tomllib.loads((workspace/"rust-toolchain.toml").read_text())["toolchain"]["channel"]
compiler=subprocess.check_output([shutil.which("rustup"),"which","--toolchain",channel,"rustc"],text=True).strip()
samples={}
for name,lib in (("baseline",baseline),("candidate",candidate)):
    binary=generated/("mcp-resource-allocation-"+name)
    subprocess.run([compiler,"--edition=2021",str(ticket/"measure-mcp-owned-resource.rs"),"-L","dependency="+str(deps),"--extern","semio_framework_repo_mcp="+str(lib),"-o",str(binary)],check=True)
    records={}
    for size in (0,1024,262144):
        result=subprocess.run([binary,str(size)],capture_output=True,check=True)
        wire=json.loads(result.stdout)
        assert wire=={"jsonrpc":"2.0","id":1,"result":{"contents":[{"uri":"repo://allocation-probe","mimeType":"text/plain","text":"x"*size}]}}
        allocated,calls=map(int,result.stderr.split())
        records[size]={"allocated":allocated,"calls":calls,"wire":hashlib.sha256(result.stdout).hexdigest()}
    samples[name]={"digest":digest(lib),"records":records}
a,b=(samples[name]["records"] for name in ("baseline","candidate"))
for size in a:
    assert a[size]["wire"]==b[size]["wire"]
    delta=(a[size]["allocated"]-a[0]["allocated"])-(b[size]["allocated"]-b[0]["allocated"])
    assert delta>=size,(size,delta)
print(json.dumps(samples))
