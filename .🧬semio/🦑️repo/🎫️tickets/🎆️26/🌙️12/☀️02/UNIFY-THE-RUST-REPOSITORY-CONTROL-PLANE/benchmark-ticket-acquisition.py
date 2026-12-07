"""🎫 Measure public search and ticket display on independently constructed dated ticket directories."""
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import tempfile
import time

TICKET=Path(__file__).resolve().parent
OUT=TICKET/"🗑️generated"
ACTORS={name:json.loads((OUT/"routes"/f"search-{name}-subject.json").read_text()) for name in ("parallel","ticket-days")}
NEEDLE="Galaxysparkle4299"


def populate(root):
    meta=root/".🧬semio/🦑️repo"
    (root/"📋️project.json").write_text("{}")
    (root/"package.json").write_text('{"workspaces":[]}')
    for month in (5,6):
        for day in range(1,22):
            for item in range(24):
                slug=f"TICKET-{item:03}"
                folder=meta/f"🎫️tickets/🎆️26/🌙️{month:02}/☀️{day:02}/{slug}"
                folder.mkdir(parents=True)
                title=NEEDLE if (month,day,item)==(5,2,7) else f"Historical ticket {item}"
                (folder/"🎫️ticket.json").write_text(json.dumps({"title":title,"description":"Scoped qualification","status":"open","interactions":[]}))
    for group in range(32):
        for leaf in range(12):
            folder=root/"domains"/f"unit{group:02}"/f"leaf{leaf:02}"
            folder.mkdir(parents=True)
            (folder/"logic.rs").write_text("pub fn logic() -> i32 { 4 }\n")


def profile(stderr):
    line=next(line for line in stderr.splitlines() if line.startswith(b"{") and b'"timeOrigin"' in line)
    return {row["phase"]:row["duration"] for row in json.loads(line)["rows"] if row["phase"].startswith("tree.")}


def main():
    for actor in ACTORS.values():
        with Path(actor["binary"]).open("rb") as stream:
            assert hashlib.file_digest(stream,"sha256").hexdigest()==actor["sha256"]
    receipt=[]
    with tempfile.TemporaryDirectory(prefix="ticket-bench-",dir=OUT) as work:
        root=Path(work)
        populate(root)
        for label,request,needle in [
            ("list-tickets",("--json","tree","monorepo","--only-ticket"),NEEDLE),
            ("search-ticket-title",("--json","search","Galaxysparkle429"),NEEDLE),
            ("query-ticket-title",("query",NEEDLE),"26/5/2/TICKET-007"),
        ]:
            rows={name:[] for name in ACTORS}
            equal=None
            for index in range(-1,5):
                for name in tuple(ACTORS)[::1 if index%2==0 else -1]:
                    start=time.monotonic_ns()
                    result=subprocess.run([ACTORS[name]["binary"],"--repo",root,"--lang=en",*request],cwd=root,
                        env={**os.environ,"SEMIO_REPO_PROFILE":"json"},capture_output=True,timeout=60,check=True)
                    assert needle.lower().encode() in result.stdout.lower(),(label,result.stdout[:1200])
                    elapsed=(time.monotonic_ns()-start)/1e6
                    digest=hashlib.sha256(result.stdout).hexdigest()
                    equal=equal or digest
                    assert digest==equal,(label,name,digest,equal)
                    if index>=0: rows[name].append({"elapsedMs":elapsed,"phases":profile(result.stderr)})
            medians={k:statistics.median(i["elapsedMs"] for i in v) for k,v in rows.items()}
            print(label,medians,flush=True)
            receipt.append({"case":label,"samples":rows,"medianMs":medians,"stdoutSha256":equal})
    file=OUT/"routes/search-ticket-acquisition-public.json"
    file.write_text(json.dumps({"tickets":1008,"actorShas":{k:v["sha256"] for k,v in ACTORS.items()},"receipt":receipt},indent=2))


if __name__=="__main__":
    main()
