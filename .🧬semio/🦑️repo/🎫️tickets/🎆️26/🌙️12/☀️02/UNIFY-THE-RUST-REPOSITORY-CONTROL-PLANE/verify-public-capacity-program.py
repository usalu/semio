"""🔎 Compare ordinary process execution through the managed and native public repo gates."""
import contextlib
import hashlib
import json
import os
import re
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").exists())
if sys.argv[1] == "child":
    print(json.dumps({
        "version": 1,
        "argv": sys.argv[2:],
        "cwd": str(Path.cwd()),
        "path": os.get_exec_path(),
        "repo": os.environ.get("SEMIO_TOOL_REPO"),
        "binary": os.environ.get("SEMIO_REPO_BINARY"),
        "workspace": os.environ.get("SEMIO_WORKSPACE_ROOT"),
        "language": os.environ.get("SEMIO_LANGUAGE"),
        "scheduled": bool(os.environ.get("SEMIO_SCHEDULED_JOB")),
        "granted": bool(os.environ.get("SEMIO_HOST_CAPACITY_GRANT")),
        "recorded": bool(os.environ.get("SEMIO_RUN_ID")),
    }, ensure_ascii=False))
    sys.exit(7)

binary, actor = (Path(value).resolve(strict=True) for value in sys.argv[2:4])
digest = hashlib.sha256(binary.read_bytes()).hexdigest()
result = []
short_base = os.environ.get("SEMIO_PROOF_SHORT_STATE_BASE")
short_scope = tempfile.TemporaryDirectory(prefix="capacity-state-",dir=short_base) if sys.argv[1] == "cold" and short_base else contextlib.nullcontext(None)
with tempfile.TemporaryDirectory(dir=generated) as temp, short_scope as short_state:
    scope = Path(temp)
    for index, case in enumerate(json.loads((root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🧪️tests/program.json").read_bytes())["cases"]):
        gate = scope / str(index)
        subprocess.run([actor, "--init", gate], check=True)
        env = {k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY")}
        env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate), SEMIO_SCHEDULER_DIRECTORY=str(gate/"scheduler"), SEMIO_REPO_PROFILE="1")
        env["PATH"] = str(Path(sys.executable).parent) + os.pathsep + env.get("PATH", "")
        if sys.argv[1]=="cold":
            state = Path(short_state)/str(index) if short_state else scope/"state"
            state.mkdir(exist_ok=True)
            namespace=(root/"node_modules").resolve(strict=True).parent.parent
            namespace_alias=state/namespace.relative_to(root/".cache")
            namespace_alias.parent.mkdir(parents=True,exist_ok=True)
            if not namespace_alias.exists(): namespace_alias.symlink_to(namespace,target_is_directory=True)
            if sys.platform=="darwin" and len(str(state).encode("utf-16-le"))>240:
                info=state.stat()
                state=Path("/.vol")/str(info.st_dev)/str(info.st_ino)
                assert state.samefile(scope/"state")
            env.update(SEMIO_MACHINE_STATE_DIRECTORY=str(state),SEMIO_RUNTIME_CACHE=str(scope/"runtimes"),CARGO_NET_OFFLINE="true")
            env["PATH"]=str(Path(sys.executable).parent)+os.pathsep+os.defpath
        if case["binaryOverride"]: env["SEMIO_REPO_BINARY"] = str(actor)
        program = sys.executable if case["absolute"] else Path(sys.executable).name
        command = [binary,"--repo",root,"--lang="+case["language"],"capacity","run","--memory=64","--cpu=1","--",program,__file__,"child",*case["args"]]
        output = subprocess.run(command,cwd=scope,env=env,capture_output=True,text=True,timeout=90)
        assert output.returncode==7,(output.returncode,output.stderr[-3500:])
        row=json.loads(output.stdout)
        assert row["argv"]==case["args"] and row["cwd"]==str(scope) and all(row[k] for k in ("granted","scheduled","recorded")),row
        assert row["repo"]==str(binary) and row["binary"]==str(actor if case["binaryOverride"] else binary),row
        profiles=re.split(r"(?m)^#repo-profile[^\n]*\tpid=(\d+)[^\n]*\n",output.stderr)
        groups=list(zip(profiles[1::2],profiles[2::2]))
        supervisors=[pid for pid,body in groups if "capacity.native.supervisor" in body]
        native=bool(supervisors)
        result.append({"case":case,"native":native,"path":row["path"],"language":row["language"],"workspace":row["workspace"]})
        if sys.argv[1] in ("native","cold"):
            assert len(supervisors)==1 and not any("door.runtime" in body for _,body in groups),groups
            assert any(pid!=supervisors[0] and "capacity.native.scheduler" in body for pid,body in groups),groups
            if sys.argv[1]=="cold":
                assert row["path"]==[str(binary.parent),*env["PATH"].split(os.pathsep)],row
                assert not (scope/"runtimes").exists()
                continue
            reference=json.loads(Path(sys.argv[4]).read_bytes())["results"][index]
            reference_path=reference["path"].copy()
            reference_path[1]=str(binary.parent)
            assert row["path"]==reference_path and row["workspace"]==reference["workspace"] and row["language"]==reference["language"],row
assert hashlib.sha256(binary.read_bytes()).hexdigest()==digest
print(json.dumps({"sha256":digest,"results":result},ensure_ascii=False))
