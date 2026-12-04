"""⏳️ Resolve the two current Cargo locks after the priority owners finish."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time
from watch_priority_owners import alive, confirmed_alive, owners, parse_watch_args

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
OUT = TICKET / "🗑️generated"
GRAPH = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/📦️packages/🦀️rust/Cargo.toml")
JOBS = [("hub",Path("🌎️hub/Cargo.toml"),Path("🌎️hub/Cargo.lock")),("stdio",Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.toml"),Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock"))]
WAIT_SECONDS = 28800
RUN_SECONDS = 3600

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def witness(prefix, expected):
    found=[]
    for path in (Path.home()/".l").glob("*/s/*.receipt.json"):
        try:
            raw=path.read_bytes(); value=json.loads(raw); full=value.get("digest",""); root=Path(value.get("snapshotRoot",""))
            if value.get("consistent") is not True or not re.fullmatch(r"sha256:[a-f0-9]{64}",full) or not full.startswith(prefix) or Path(value.get("liveRoot","")).resolve()!=ROOT or not all((root/p).is_file() and digest(root/p)==h for p,h in expected.items()): continue
            found.append({"snapshot":full,"receiptSha256":hashlib.sha256(raw).hexdigest(),"files":{str(p):h for p,h in expected.items()}})
        except (OSError,ValueError,TypeError): continue
    if len({x["snapshot"] for x in found})!=1: return None
    return found[0]

def parse_args(argv=None):
    parser=argparse.ArgumentParser(add_help=False)
    parser.add_argument("--scope",choices=("hub","stdio"),default=None)
    scope,remaining=parser.parse_known_args(argv)
    args=parse_watch_args(remaining)
    args.scope=scope.scope
    return args

def selected_jobs(scope):
    return [job for job in JOBS if scope is None or job[0]==scope]

def main():
    args=parse_args()
    priority=owners(args)
    log_path=OUT / ("cad-locked-metadata-watch-"+args.label+".log")
    with log_path.open("x",encoding="utf-8",buffering=1) as log:
        def say(line): print(line,file=log,flush=True)
        say("Owner PID %d; awaiting exact priority owners %s" % (os.getpid(),json.dumps(priority)))
        query=["repo","tools","exec","--light","bun","--","-e","const p=require(\"./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts\");process.stdout.write(p.hostWardenDirectoryV1())"]
        try: directory=Path(subprocess.run(query,cwd=ROOT,check=True,capture_output=True,text=True,timeout=30).stdout.strip())
        except (OSError,subprocess.SubprocessError) as error: say("SKIPPED: warden path unavailable: "+str(error)); return 2
        pending=dict(priority); deadline=time.monotonic()+WAIT_SECONDS
        while time.monotonic()<deadline:
            for name,pid in list(pending.items()):
                if not alive(pid): say("Priority %s PID %d ended"%(name,pid)); del pending[name]
            if not pending:
                try:
                    state=json.loads((directory/"state.json").read_text()); age=time.time()*1000-state["atMs"]
                    if state.get("mode")=="enforce" and state.get("hold") is False and 0<=age<15000 and confirmed_alive(state["pid"]): break
                except (OSError,ValueError,TypeError,KeyError): pass
            time.sleep(10)
        else: say("SKIPPED: priority owners or clear fresh warden unavailable: "+str(pending)); return 124
        verdicts=[]
        for name,manifest,lock in selected_jobs(args.scope):
            expected={p:digest(ROOT/p) for p in (GRAPH,manifest,lock)}
            cmd=["repo","cargo","--store=shared","--configuration=prototype","--parallelism=1","--","metadata","--locked","--format-version","1","--manifest-path",str(ROOT/manifest)]
            output=OUT/("cad-locked-metadata-"+name+"-"+args.label+".jsonl"); errors=OUT/("cad-locked-metadata-"+name+"-"+args.label+".stderr.log")
            say("Starting %s once: %s"%(name,json.dumps(cmd,ensure_ascii=False)))
            with output.open("x",encoding="utf-8") as stdout,errors.open("x",encoding="utf-8") as stderr:
                child=subprocess.Popen(cmd,cwd=ROOT,stdout=stdout,stderr=stderr)
                try: code=child.wait(timeout=RUN_SECONDS)
                except subprocess.TimeoutExpired:
                    child.terminate()
                    try: child.wait(timeout=30)
                    except subprocess.TimeoutExpired: child.kill();child.wait()
                    say("%s REFUSED: owner deadline elapsed"%name);verdicts.append(False);continue
            combined=errors.read_text(encoding="utf-8",errors="replace")+"\n"+output.read_text(encoding="utf-8",errors="replace")
            match=re.search(r"Source snapshot (sha256:[a-f0-9]{12,64})\b",combined)
            proof=witness(match.group(1),expected) if match else None
            metadata=False
            with output.open(encoding="utf-8",errors="replace") as stream:
                for line in stream:
                    try:
                        value=json.loads(line)
                        if isinstance(value,dict) and isinstance(value.get("packages"),list) and isinstance(value.get("resolve"),dict): metadata=True;break
                    except ValueError: pass
            ok=code==0 and proof is not None and metadata
            if proof is not None:(OUT/("cad-locked-metadata-"+name+"-"+args.label+"-source.json")).write_text(json.dumps(proof,ensure_ascii=False,indent=2)+"\n")
            say("%s %s: exit=%d, metadata=%s, source=%s"%(name,"PASS" if ok else "REFUSED",code,metadata,"verified" if proof else "unverified"));verdicts.append(ok)
        return 0 if all(verdicts) else 2

if __name__=="__main__": raise SystemExit(main())
