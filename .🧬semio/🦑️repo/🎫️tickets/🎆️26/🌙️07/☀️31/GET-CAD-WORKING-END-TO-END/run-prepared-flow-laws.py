"""🧪️ Run the two exact local and two-replica Flow History laws under Repo admission."""
import argparse
import hashlib
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
import time
import tomllib

workspace = Path.cwd()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
name = "semio-s-artifact-flow-flow-unit-tests-2"
sys.dont_write_bytecode = True

def parse_arguments(argv):
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("label")
    parser.add_argument("--wait-pid",type=int,action="append",default=[])
    parser.add_argument("--wait-seconds",type=int,default=21600)
    args=parser.parse_args(argv)
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*",args.label) or len(args.label)>32:parser.error("use a lowercase alphanumeric log label")
    if any(pid<=0 for pid in args.wait_pid):parser.error("wait PID must be positive")
    if not 1<=args.wait_seconds<=86400:parser.error("wait bound must be between 1 and 86400 seconds")
    return args

def wait_for_owners(pids,seconds,*,alive,now=time.monotonic,sleep=time.sleep,notice=print):
    """⏳️ Await exact process retirement before requesting any capacity."""
    deadline=now()+seconds;pending=set(pids)
    while pending:
        for pid in tuple(pending):
            if not alive(pid):pending.remove(pid);notice(f"Priority PID {pid} ended")
        if not pending:return True
        if now()>=deadline:notice(f"Wait for priority PIDs timed out: {sorted(pending)}");return False
        sleep(min(10,max(0,deadline-now())))
    return True

def source_paths(workspace,owner):
    plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
    flow_snapshot = workspace / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🌊️flow"
    return [
    workspace / plugin / "🧵️instance/🧾️typed-operations/📥️staging/📬️publication/👶️child-operation-unit/🦀️.rs",
    workspace / plugin / "🧩️composition/📬️publication/🦀️.rs",
    workspace / "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🦀️.rs",
    workspace / plugin / "🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs",
    workspace / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs",
    flow_snapshot / "🧬️schema/🧬️mutations/🦀️.rs",
    flow_snapshot / "🚪️io/💾️binary/🧬️mutations/🦀️.rs",
    flow_snapshot / "🚪️io/💾️binary/🧬️mutations/📦️packages/🦀️rust/🦀️.rs",
    workspace / "🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/🦀️.rs",
    workspace / plugin / "📜️declaration/🪟️surface/🧬️artifact-codec-table-and-replay/🦀️.rs",
    workspace / plugin / "🦀️.rs",
    workspace / plugin / "📜️declaration/🪟️surface/🦀️.rs",
    workspace / plugin / "📜️declaration/🪟️surface/🧬️artifact-codec-table-and-replay/📋️child-row.rs",
    workspace / plugin / "🧵️instance/📥️staging/🧬️composer-api/🦀️.rs",
    owner / "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs",
    owner / "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/🧪️tests/🔬️unit/🦀️.rs",
    workspace / plugin / "🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs",
]


def receipt(sources):
    return {str(path.relative_to(workspace)): hashlib.sha256(path.read_bytes()).hexdigest() for path in sources}

def native_verdict(path,laws):
    """🧾️ Require both exact named results and a matching Repo source binding."""
    snapshots=[]
    bound=[]
    verdicts=[]
    summaries=[]
    heartbeat_test=None
    with path.open(encoding="utf-8",errors="replace") as log:
        for line in log:
            if heartbeat_test is not None:
                if line.rstrip("\n")=="ok":
                    verdicts.append((heartbeat_test,"ok"))
                heartbeat_test=None
            if marker:=re.match(r"^Source snapshot (sha256:[a-f0-9]+): .*This run reads only the snapshot",line):
                snapshots.append(marker[1])
            if marker:=re.fullmatch(r"Result is bound to source snapshot (sha256:[a-f0-9]+) \(root\)\.\n?",line):
                bound.append(marker[1])
            if row:=re.fullmatch(r"test (\S+) \.\.\. (ok|FAILED|ignored)\n?",line):
                verdicts.append((row[1],row[2]))
            if heartbeat:=re.fullmatch(r"test (\S+) \.\.\. \[repo\] still working after \d+ s; last phase started: source\.inventory\.imports\n?",line):
                heartbeat_test=heartbeat[1]
            if line.startswith("test result:"):
                summaries.append(line.rstrip())
    return (len(snapshots)==1 and snapshots==bound
            and sorted(verdicts)==sorted((law,"ok") for law in laws)
            and len(summaries)==1
            and re.match(r"test result: ok\. 2 passed; 0 failed; 0 ignored(?:;|$)",summaries[0]) is not None)


def main(argv):
    args=parse_arguments(argv)
    log_path=generated/f"native-{args.label}.log"
    with log_path.open("x",encoding="utf-8",buffering=1) as log:
        def notice(line):
            print(line,file=log,flush=True)
        notice(f"Flow partner-law owner PID {os.getpid()}; awaiting {args.wait_pid}")
        if args.wait_pid:
            alive=runpy.run_path(str(ticket/"watch_priority_owners.py"))["alive"]
            if not wait_for_owners(args.wait_pid,args.wait_seconds,alive=alive,notice=notice):
                return 124
        scope=workspace/"✏️s/🔌️plugins/🌊️flow"
        package=next(p for p in scope.rglob("Cargo.toml") if tomllib.loads(p.read_text()).get("package",{}).get("name")==name)
        owner=(package.parent/tomllib.loads(package.read_text())["package"]["workspace"]).resolve()
        member=package.parent.relative_to(owner).as_posix()
        if member not in tomllib.loads((owner/"Cargo.toml").read_text())["workspace"]["members"]:
            raise ValueError("Flow test package is outside its owning Cargo workspace")
        sources=source_paths(workspace,owner)
        prefix="mirror::editor::flow::commands::node_graph_edit::tests::"
        laws=[prefix+"a_member_finalize_reaches_the_other_replica_on_the_member_lane",prefix+"withdrawing_a_node_drag_in_history_puts_the_node_back"]
        command=["repo","cargo","--store=shared","--configuration=prototype","--parallelism=1",
                 "--","test","--manifest-path",str(package),"-p",name,"--lib","--",*laws,
                 "--exact","--test-threads=1","--nocapture"]
        before=receipt(sources)
        notice(f"Flow test workspace {owner}")
        notice(f"Tracked source hashes immediately before Cargo {before}")
        environment={**os.environ,"SEMIO_LANGUAGE":"en","RUST_MIN_STACK":"67108864"}
        detail=generated/f"link-{args.label}.log"
        with detail.open("x",encoding="utf-8",buffering=1) as output:
            result=subprocess.run(command,cwd=workspace,env=environment,stdout=output,stderr=subprocess.STDOUT)
        passed=native_verdict(detail,laws)
        unchanged=before==receipt(sources)
        code=result.returncode or (0 if passed and unchanged else 1)
        notice(f"Tracked sources unchanged across retry {unchanged}")
        notice(f"Both exact Flow verdicts present {passed}")
        notice(f"Native Flow prepared member laws exit {code}")
    return code

if __name__=="__main__":raise SystemExit(main(sys.argv[1:]))
