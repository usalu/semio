"""🗓️ Check the Rust scheduler query against the exact release dependency archives."""
from collections import defaultdict
from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib

lane=Path(sys.argv[1]).resolve(strict=True)
compiler=Path(sys.argv[2]).resolve(strict=True)
sdk=Path(sys.argv[3]).resolve(strict=True)
crate="semio-framework-repo-scheduler-command"
rustname=crate.replace("-","_")
library=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library").resolve(strict=True)
scheduler=library/"🏗️build/🗓️scheduler"
implementation=scheduler/"⌨️command/🦀️.rs"
tests=scheduler/"🧪️tests/⌨️command/🦀️.rs"
tick_cases=scheduler/"🧪️tests/⏱️tick/🦀️.rs"
store_cases=scheduler/"🧪️tests/💾️store/🦀️.rs"
manifest=scheduler/"⌨️command/📦️packages/🦀️rust/Cargo.toml"
deps=tomllib.loads(manifest.read_text())["dependencies"]
receipts=[path for path in lane.glob(f"{crate}/*/out/lib*.rmeta.semio-deps")
          if path.name==f"lib{rustname}-{path.parent.parent.name}.rmeta.semio-deps"]
assert len(receipts)==1,[path.parent.parent.name for path in receipts]
receipt=receipts[0]
by_name=defaultdict(set)
for artifact,_ in json.loads(receipt.read_bytes())["dependencies"]:
    by_name[artifact.rsplit("-",1)[0]].add(artifact)

by_file=defaultdict(list)
outdirs=sorted(lane.glob("*/*/out"))
for directory in outdirs:
    for path in directory.iterdir():
        if path.suffix in (".rlib",".rmeta"):
            by_file[path.name].append(path)

def authenticate(artifact):
    candidates=by_file[artifact]
    assert len(candidates)==1,(artifact,len(candidates))
    path=candidates[0]
    evidence=json.loads(path.with_name(path.name+".semio-key").read_bytes())
    with path.open("rb") as stream:
        assert file_digest(stream,"sha256").hexdigest()==evidence["sha256"]
    return path

input_files=[implementation,scheduler/"⏱️tick/🦀️.rs",scheduler/"🔒️writer/🦀️.rs",tests]
def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream,"sha256").hexdigest()
source_hashes=[digest(path) for path in input_files]
with tempfile.TemporaryDirectory(dir=Path(__file__).parent/"🗑️generated",prefix="qs-rust-") as directory:
    work=Path(directory).resolve()
    src=work/"probe.rs"
    src.write_text(f"""
#[path = {json.dumps(str(implementation),ensure_ascii=False)}]
mod command;
#[cfg(test)]
extern crate self as semio_framework_repo_scheduler_command;
#[cfg(test)]
pub use command::seam;
#[cfg(test)]
mod laws {{
    use super::command::seam::{{number,policy,snapshot,store,store_protocol}};
    use super::command::seam::tick::{{expire,Owner}};
    use serde_json::Value;
    #[path = {json.dumps(str(tests),ensure_ascii=False)}]
    mod cases;
}}
#[cfg(test)]
mod tick {{
    use super::command::seam::{{number,policy,store,text}};
    use super::command::seam::tick::{{apply,due,Owner}};
    use semio_framework_warden_pause as warden_pause;
    use serde_json::{{json,Value}};
    use std::collections::BTreeSet;
    #[path = {json.dumps(str(tick_cases),ensure_ascii=False)}]
    mod cases;
}}
#[cfg(test)]
mod store {{
    use super::command::seam::policy;
    use super::command::seam::store::apply;
    use serde_json::{{json,Value}};
    #[path = {json.dumps(str(store_cases),ensure_ascii=False)}]
    mod cases;
}}
#[cfg(not(test))]
fn main() {{
    let argv: Vec<_> = std::env::args().skip(1).collect();
    std::process::exit(command::try_run(&argv).unwrap_or(75));
}}
""")
    env={**os.environ,"SDKROOT":str(sdk),"TMPDIR":str(work),"TMP":str(work),"TEMP":str(work),"SEMIO_TEST_ARTIFACT_DIR":str(work)}
    for name in ("SEMIO_SEALED_PARTITION_PIN","SEMIO_SEALED_PARTITION_ROOT","SEMIO_SEALED_PARTITION_DIGEST",
                 "SEMIO_SEALED_DOOR_DIGEST","SEMIO_REPO_IMPLEMENTATION","SEMIO_RUNTIME","SEMIO_REPO_SEAL"):
        env.pop(name,None)
    target=Path(subprocess.check_output([compiler,"--print","target-libdir"],text=True).strip())
    flags=["--edition=2024","-Adead_code","-Aunused_imports","-Zunstable-options","-Clinker-flavor=darwin-lld","-Clinker="+str(target.parent/"bin/rust-lld")]
    for dependency in sorted(deps):
        name=dependency.replace("-","_")
        exact=by_name[name]
        assert len(exact)==1,(name,exact)
        artifact=next(iter(exact))
        for extension in (".rlib",".rmeta"):
            flags.append(f"--extern={name}={authenticate('lib'+artifact+extension)}")
    flags.extend(f"-Ldependency={path}" for path in outdirs if path.is_dir())
    response=work/"rustc-args"
    response.write_text("\n".join(flags)+"\n",encoding="utf-8")
    executable=work/"probe"
    subprocess.run([compiler,"@"+str(response),"--test",str(src),"-o",str(executable)],env=env,check=True)
    subprocess.run([executable],env=env,check=True)
    if "--laws-only" not in sys.argv[4:]:
        subprocess.run([compiler,"@"+str(response),str(src),"-o",str(executable)],env=env,check=True)
        observe=Path(__file__).with_name("scheduler-query-public.py")
        subprocess.run([sys.executable,str(observe),str(executable),digest(executable),"--scheduler"],env=env,check=True)
    assert source_hashes==[digest(path) for path in input_files]
    print(json.dumps({"frozen_linkage":receipt.parent.parent.name,"source_files":len(input_files),"direct_dependencies":len(deps)}))
