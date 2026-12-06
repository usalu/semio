"""📦 Compare MCP tool and prompt allocations against exact pre-change and candidate libraries."""
from pathlib import Path
import hashlib
import json
import shutil
import subprocess
import tomllib

ticket = Path(__file__).resolve().parent
workspace = next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
generated = ticket/"🗑️generated"
deps = generated/"entry/debug/deps"
original = next((generated/"resource-owned-baseline").glob("libsemio_framework_repo_mcp-*.rlib"))
channel = tomllib.loads((workspace/"rust-toolchain.toml").read_text())["toolchain"]["channel"]
compiler = subprocess.check_output([shutil.which("rustup"), "which", "--toolchain", channel, "rustc"], text=True).strip()
records = {}
for variant, library in (("original",original), ("candidate",deps/original.name)):
    binary = generated/("mcp-handler-probe-"+variant)
    subprocess.run([compiler,"--edition=2021",str(ticket/"measure-mcp-owned-resource.rs"),"-L","dependency="+str(deps),"--extern","semio_framework_repo_mcp="+str(library),"-o",str(binary)],check=True)
    records[variant] = {"library":hashlib.sha256(library.read_bytes()).hexdigest()}
    for method in ["tool","prompt"]:
        samples = {}
        for size in [0,1024,262144]:
            process = subprocess.run([binary,str(size),method],capture_output=True,check=True)
            content = {"type":"text"}
            if size: content["text"] = "x"*size
            expected = {"content":[content],"structuredContent":{"value":"x"*size}} if method=="tool" else {"messages":[{"role":"user","content":content}]}
            assert json.loads(process.stdout)=={"jsonrpc":"2.0","id":1,"result":expected}
            allocated,calls = map(int,process.stderr.split())
            samples[size] = {"bytes":allocated,"calls":calls,"wire":hashlib.sha256(process.stdout).hexdigest()}
        records[variant][method] = samples
for method, copies in [("tool",2),("prompt",1)]:
    old,new = (records[v][method] for v in ("original","candidate"))
    for size in old:
        assert old[size]["wire"]==new[size]["wire"]
        delta = (old[size]["bytes"]-new[size]["bytes"])-(old[0]["bytes"]-new[0]["bytes"])
        assert delta>=size*copies,(method,size,delta)
print(json.dumps(records))
