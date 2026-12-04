"""⏳️ Run the source-bound cold-pair host law after named priority owners retire."""
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import time
from watch_priority_owners import alive, confirmed_alive, owners, parse_watch_args

TICKET=Path(__file__).resolve().parent
ROOT=TICKET.parents[6]
OUT=TICKET/"🗑️generated"
WITNESS=runpy.run_path(str(TICKET/"watch-cad-cargo-lock-proof.py"))["witness"]
ACTOR=Path("🧰️framework/🔨️modules/🎭️actor/📥️cold-pair")
PLUGIN=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
HOST=PLUGIN/"🖥️host/📥️cold-pair"
TEST=HOST/"🧪️tests/📥️cold-pair/🦀️.rs"
SOURCES=[ACTOR/"🦀️.rs",ACTOR/"🧬️schema/🔣️.json",ACTOR/"🧪️tests/🧫️fixtures/🔣️.json",Path("🧰️framework/🔨️modules/🎠️kernel/📥️cold-pair/🦀️.rs"),HOST/"🦀️.rs",TEST,PLUGIN/"🧬️guest-contract/🦀️.rs",PLUGIN/"🧬️schema/📜️reactor.wit",PLUGIN/"⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs"]
WAIT_SECONDS=28800
RUN_SECONDS=9000

def hashes():
    """🔐️ Pin every named source used by the ingress and receipt law."""
    return {p:hashlib.sha256((ROOT/p).read_bytes()).hexdigest() for p in SOURCES}

def result_ok(doc,text):
    """🧪️ Require both actual native laws and an unshared positive Cargo result."""
    if not isinstance(doc,dict) or doc.get("version")!=1 or doc.get("status")!="passed":return False
    rows=doc.get("files")
    if not isinstance(rows,list) or len(rows)!=1:return False
    row=rows[0]
    if row.get("file")!=str(TEST) or row.get("mode")!="cargo" or row.get("status")!="passed" or row.get("shared") or type(row.get("pass")) is not int or row["pass"]<2 or row.get("fail")!=0:return False
    return all(re.search(r"(?m)^test [^\n]*"+re.escape(name)+r" \.\.\. ok\s*$",text) for name in ("neutral_cold_ingress_variants_preserve_authority_and_refuse_hostile_wit","native_cold_pages_use_dedicated_bounded_input"))

def main():
    args=parse_watch_args();priority=owners(args)
    log_path=OUT/("cold-host-law-watch-"+args.label+".log")
    with log_path.open("x",encoding="utf8",buffering=1) as log:
        def say(line):print(line,file=log,flush=True)
        if not all(confirmed_alive(pid) for pid in priority.values()):say("REFUSED: a priority owner was not positively live at arming");return 2
        expected=hashes()
        say("Owner PID %d; awaiting %s; source hashes %s"%(os.getpid(),json.dumps(priority),json.dumps({str(p):h for p,h in expected.items()},ensure_ascii=False)))
        query=["repo","tools","exec","--light","bun","--","-e","const p=require(\"./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts\");process.stdout.write(p.hostWardenDirectoryV1())"]
        try:directory=Path(subprocess.run(query,cwd=ROOT,check=True,capture_output=True,text=True,timeout=30).stdout.strip())
        except (OSError,subprocess.SubprocessError) as error:say("REFUSED: warden path unavailable: "+str(error));return 2
        pending=dict(priority);deadline=time.monotonic()+WAIT_SECONDS
        while time.monotonic()<deadline:
            for name,pid in list(pending.items()):
                if not alive(pid):say("Priority %s PID %d ended"%(name,pid));del pending[name]
            if not pending:
                try:
                    state=json.loads((directory/"state.json").read_text());age=time.time()*1000-state["atMs"]
                    if state.get("mode")=="enforce" and state.get("hold") is False and 0<=age<15000 and confirmed_alive(state["pid"]):break
                except (OSError,ValueError,TypeError,KeyError):pass
            time.sleep(10)
        else:say("SKIPPED: priority owners or fresh enforcing warden unavailable");return 124
        if hashes()!=expected:say("SKIPPED: relevant source changed while waiting");return 2
        cmd=["repo","test-file","--lang=en","--json","--",str(TEST)];say("Starting once: "+json.dumps(cmd,ensure_ascii=False))
        result=OUT/("cold-host-law-result-"+args.label+".json");errors=OUT/("cold-host-law-stderr-"+args.label+".log")
        with result.open("x",encoding="utf8") as out,errors.open("x",encoding="utf8") as err:
            child=subprocess.Popen(cmd,cwd=ROOT,stdout=out,stderr=err)
            try:code=child.wait(timeout=RUN_SECONDS)
            except subprocess.TimeoutExpired:
                child.terminate()
                try:child.wait(timeout=30)
                except subprocess.TimeoutExpired:child.kill();child.wait()
                say("REFUSED: test-file deadline elapsed");return 124
        text=errors.read_text(encoding="utf8",errors="replace")+"\n"+result.read_text(encoding="utf8",errors="replace")
        match=re.search(r"Source snapshot (sha256:[a-f0-9]{12,64})\b",text)
        proof=WITNESS(match.group(1),expected) if match else None
        try:passed=result_ok(json.loads(result.read_text()),text)
        except (OSError,ValueError,TypeError,AttributeError):passed=False
        if proof:(OUT/("cold-host-law-source-"+args.label+".json")).write_text(json.dumps(proof,ensure_ascii=False,indent=2)+"\n")
        ok=code==0 and passed and proof is not None;say("%s: exit=%d, exact-laws=%s, source=%s"%("PASS" if ok else "REFUSED",code,passed,"verified" if proof else "unverified"));return 0 if ok else 2

if __name__=="__main__":raise SystemExit(main())
