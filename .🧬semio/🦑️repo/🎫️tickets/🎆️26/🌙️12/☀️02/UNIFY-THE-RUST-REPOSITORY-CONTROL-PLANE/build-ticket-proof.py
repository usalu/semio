"""🎫 Link the production repository port against the qualified build's emitted dependencies."""
from pathlib import Path
import json
import subprocess
import sys
import tomllib

t = Path(__file__).resolve().parent
g = t / "🗑️generated"
source = next(Path.cwd().glob("*/🛍️products/🦑️repo/🔨️modules/⌨️cli/🔌️mcp-verb/*.rs"))
manifest = next(source.parent.glob("📦*/*/Cargo.toml"))
names = [name.replace("-","_") for name in tomllib.loads(manifest.read_text())["dependencies"]]
rust = Path(sys.argv[2])
artifacts = {}
dirs = set()
for line in Path(sys.argv[1]).read_text().splitlines():
    if not line.startswith('{"reason":"compiler-artifact"'):
        continue
    info = json.loads(line)
    for filename in info["filenames"]:
        path = Path(filename)
        if path.suffix not in (".rmeta",".rlib",".so",".dylib",".dll"):
            continue
        dirs.add(path.parent)
        name = info["target"]["name"]
        if info["profile"]["opt_level"] == "3" or name not in artifacts:
            artifacts[name] = path

dest = g / "lifecycle-check"
dest.mkdir(exist_ok=True)
flags = [rust,"--edition=2021",*[arg for directory in sorted(dirs) for arg in ("-L","dependency="+str(directory))]]
lib = dest/"libsemio_framework_repo_cli_mcp_verb.rlib"
subprocess.run([*flags,"--crate-type=rlib","--crate-name","semio_framework_repo_cli_mcp_verb",
    *[arg for name in names for arg in ("--extern",name+"="+str(artifacts[name]))],source,"-o",lib],check=True)
flags.extend(["-C","lto=thin","-C","codegen-units=1"])
subprocess.run([*flags,"--extern","semio_framework_repo_cli_mcp_verb="+str(lib),"--extern",
    "semio_framework_repo_mcp="+str(artifacts["semio_framework_repo_mcp"]),t/"serve-ticket-proof.rs","-o",dest/"repo"],check=True)
