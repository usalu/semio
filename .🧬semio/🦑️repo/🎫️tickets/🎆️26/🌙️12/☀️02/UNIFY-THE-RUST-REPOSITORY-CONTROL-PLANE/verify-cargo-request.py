"""🛂 Exercise the public native Cargo request gate and the preserved compiler owner."""
import argparse
import json
import os
from pathlib import Path
import signal
import subprocess
import time

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("candidate",type=Path)
parser.add_argument("checkout",type=Path)
parser.add_argument("--positive",type=Path,metavar="EVIDENCE_DIRECTORY")
args=parser.parse_args()
binary,root=args.candidate.resolve(),args.checkout.resolve()
launcher=root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher"
schema=json.loads((launcher/"🧬️schema/🔣️.json").read_bytes())["definitions"]
corpus=json.loads((launcher/"🧪️tests/🔣️.json").read_bytes())
cases={
    "missing-store":"missingOptions",
    "missing-configuration":"missingOptions",
    "missing-delimiter":"missingDelimiter",
    "unknown-store":"invalidRequest",
    "unknown-configuration":"invalidRequest",
    "fresh-lane-isolated-refused":"isolatedFreshLane",
    "fresh-lane-repeated-refused":"repeatedFreshLane",
    "zero-parallelism":"invalidParallelism",
    "mode-conflict":"conflictingConfiguration",
}
env={**os.environ,"SEMIO_REPO_PROFILE":"1"}
for key in ("SEMIO_BUILD_MODE","SEMIO_BUILD_TOOL","SEMIO_BUILD_GRAPH_POLICY","SEMIO_BUILD_WORKERS",
            "SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_SOURCE_SNAPSHOT","SEMIO_SOURCE_SNAPSHOT_USED","SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT"):
    env.pop(key,None)
for row in corpus["arguments"]:
    key=cases.pop(row["name"],None)
    if key is None:
        continue
    for language in ("en","de"):
        tail=row["argv"]
        if language=="de":
            words=["--lang=de","build","--tool","semio","cargo",*tail]
        else:
            words=["--lang=en","cargo",*tail]
        start=time.monotonic()
        result=subprocess.run([binary,"--repo",root,*words],cwd=root,env={**env,**row["environment"]},
                              capture_output=True,text=True,timeout=8)
        text=schema["ArgumentDiagnostics"]["const"][key][language].replace("{stores}","shared|isolated").replace("{configurations}","prototype|release")
        assert result.returncode==2 and not result.stdout,(row["name"],language,result)
        assert result.stderr.splitlines()[0]==text,(row["name"],language,result.stderr)
        assert any("\tcli.native.served\t" in line and line.endswith("\tcargo") for line in result.stderr.splitlines()),result.stderr
        assert "\tdoor.runtime\t" not in result.stderr,result.stderr
        print(row["name"],language,round(1000*(time.monotonic()-start),1),flush=True)
assert not cases,cases

if args.positive:
    args.positive=args.positive.resolve()
    workspace=args.positive/"workspace"
    workspace.mkdir(parents=True,exist_ok=True)
    assert workspace.is_relative_to(root)
    manifest=workspace/"Cargo.toml"
    manifest.write_text('[workspace]\n[package]\nname="cargo_request_probe"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (workspace/"Cargo.lock").write_text('version = 4\n\n[[package]]\nname = "cargo_request_probe"\nversion = "0.1.0"\n')
    (workspace/"lib.rs").write_text("pub fn value() -> u32 { 173 }\n")
    request=["cargo","--store","shared","--configuration=prototype","--parallelism=1",
             "--","metadata","--format-version","1","--no-deps","--locked","--offline","--manifest-path",str(manifest)]
    stdout=args.positive/"cargo-metadata.stdout"
    stderr=args.positive/"cargo-metadata.stderr"
    with stdout.open("wb") as out,stderr.open("wb") as err:
        with subprocess.Popen([binary,"--repo",root,"--lang=en",*request],cwd=root,
                env={**env,"SEMIO_OFFLOAD":"never","SEMIO_SOURCE_SNAPSHOT_MODE":"off"},
                stdout=out,stderr=err,start_new_session=os.name=="posix",
                creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if os.name=="nt" else 0) as owned:
            try:
                status=owned.wait(timeout=180)
            except subprocess.TimeoutExpired:
                owned.send_signal(signal.CTRL_BREAK_EVENT if os.name=="nt" else signal.SIGINT)
                try:
                    owned.wait(timeout=15)
                except subprocess.TimeoutExpired:
                    owned.terminate()
                    owned.wait(timeout=15)
                raise
    diagnostics=stderr.read_text()
    assert status==0,(status,diagnostics[-7500:])
    metadata=json.loads(stdout.read_bytes())
    assert [row["name"] for row in metadata["packages"]]==["cargo_request_probe"]
    assert metadata["workspace_root"]==str(workspace)
    assert metadata["packages"][0]["manifest_path"]==str(manifest)
    assert "\tcargo.ingress.checked\t" in diagnostics and "\tdoor.runtime\t" in diagnostics,diagnostics[-1500:]
    print("owned Cargo metadata",len(metadata["packages"]),flush=True)
