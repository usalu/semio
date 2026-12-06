"""📈 Compare policy-sized scheduling and the live capacity child through the public CLI."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

TICKET=Path(__file__).resolve().parent
GENERATED=TICKET/"🗑️generated"
ROOT=Path.cwd().resolve()
FIXTURES=ROOT/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/📈️learn/🧪️tests"
SELF=Path(__file__).resolve()


def events(directory):
    journal=directory/"log.ndjson"
    return [json.loads(line)["e"] for line in journal.read_bytes().splitlines() if line.endswith(b"}")] if journal.exists() else []


def child():
    gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"])
    directory=Path(os.environ["SEMIO_SCHEDULER_DIRECTORY"])
    job=os.environ["SEMIO_SCHEDULED_JOB"]
    grant=os.environ["SEMIO_HOST_CAPACITY_GRANT"]
    grant_row=json.loads((gate/"grants"/(grant+".json")).read_bytes())
    estimate,=[row["request"]["estimate"] for row in events(directory) if row["type"]=="submitted" and row["jobId"]==job]
    assert grant_row["id"]==grant
    output=dict(estimate=estimate,booking=grant_row["reservedMegabytes"],retained=grant_row.get("retainReservation",False),
        job=job,argv=sys.argv[2:],cwd=os.getcwd())
    print(json.dumps(output,ensure_ascii=False),flush=True)
    raise SystemExit(7)


def profiles(stderr):
    return [(int(match.group(1)),match.group(0)) for match in
            re.finditer(r"(?ms)^#repo-profile\tversion=1\tpid=(\d+)\tunit=ms\n.*?^#total[^\n]*",stderr)]


def verify():
    cli,initializer=[Path(item).resolve(strict=True) for item in sys.argv[2:4]]
    mode=sys.argv[4] if len(sys.argv)>4 else "native"
    digest=lambda file:hashlib.sha256(file.read_bytes()).hexdigest()
    witnesses={str(path):digest(path) for path in [cli,initializer]}
    result=[]
    with tempfile.TemporaryDirectory(dir=GENERATED,prefix="learned-public-") as temporary:
        base=Path(temporary).resolve()
        for row in json.loads((FIXTURES/"public.json").read_text()):
            scope=base/row["mode"]
            scope.mkdir()
            cwd=scope/"cwd"
            cwd.mkdir()
            gate=scope/"g"
            scheduler=scope/"s"
            subprocess.run([initializer,"--init",gate],check=True,capture_output=True,timeout=10)
            authored=gate/"estimates.json"
            if row["mode"]=="malformed":
                authored.write_text("{bad")
            if row["mode"]=="measured":
                now=time.time_ns()//1_000_000
                samples=[dict(atMs=now,ratioBasisPoints=10_000,activeMilliseconds=1000,peakMegabytes=1024) for _ in range(4)]
                authored.write_text(json.dumps(dict(version=1,measure="footprint",classes={"phase:compile":dict(samples=samples)})))
            blocked={"SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY","SEMIO_AGENT_SESSION"}
            env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in blocked}
            env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scheduler),SEMIO_LANGUAGE=row["language"],
                       SEMIO_REPO_PROFILE="1",SEMIO_AGENT_SESSION_DIRECTORY=str(scope/"a"),SEMIO_AGENT="estimate-proof")
            prefix=[str(cli),"--repo",str(ROOT),"--lang="+row["language"]]
            flags=["--memory=64","--cpu=1"] if row["mode"]=="explicit" else ["--operation=tool-query","--jobs=5"]
            operands=["", "space > arg", "☃"]
            command=[*prefix,"capacity","run",*flags,"--",*prefix,"tools","exec","--light","python","--",str(SELF),"child",*operands]
            with subprocess.Popen(command,cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True) as child_process:
                stdout,stderr=child_process.communicate(timeout=90)
            assert child_process.returncode==7,(mode,row,child_process.returncode,stdout[-5500:],stderr[-7000:])
            out=json.loads(stdout)
            assert out["estimate"]==row["estimate"] and out["booking"]==row["booking"],(mode,row,out)
            assert out["retained"]==(row["mode"]=="explicit") and Path(out["cwd"]).resolve()==cwd and out["argv"]==operands,out
            owner=[body for pid,body in profiles(stderr) if pid==child_process.pid]
            expected_native=(mode=="native" or row["mode"]=="explicit")
            assert any("capacity.native.supervisor" in body for body in owner)==expected_native,stderr[-6000:]
            if expected_native:
                assert all("door.runtime" not in body for body in owner),stderr[-6000:]
                assert any(pid!=child_process.pid and "capacity.native.scheduler" in body for pid,body in profiles(stderr)),stderr[-6000:]
            rows=events(scheduler)
            assert len([item for item in rows if item["type"]=="completed" and item["jobId"]==out["job"]])==1
            assert not list((gate/"grants").glob("*.json")) and not list((gate/"queue").glob("*.json"))
            result.append(dict(language=row["language"],mode=row["mode"],estimate=out["estimate"],booking=out["booking"],
                               supervisor=expected_native,clean=True,exit=7))
        for flag,language in [("--operation=interactive-service","en"),("--unit=malformed","de")]:
            scope=base/("invalid-"+language)
            scope.mkdir()
            gate=scope/"g"
            subprocess.run([initializer,"--init",gate],check=True,capture_output=True,timeout=10)
            blocked={"SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY","SEMIO_AGENT_SESSION"}
            env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in blocked}
            env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/"s"),SEMIO_LANGUAGE=language,
                       SEMIO_REPO_PROFILE="1",SEMIO_AGENT_SESSION_DIRECTORY=str(scope/"a"),SEMIO_AGENT="estimate-proof")
            prefix=[str(cli),"--repo",str(ROOT),"--lang="+language]
            denied=subprocess.run([*prefix,"capacity","run",flag,"--",*prefix,"tools","exec","--light","python","--",str(SELF),"child"],
                                  cwd=scope,env=env,capture_output=True,text=True,timeout=60)
            assert denied.returncode not in (0,7) and not denied.stdout,(flag,denied.returncode,denied.stdout,denied.stderr[-3000:])
            assert "capacity.native.supervisor" not in denied.stderr and not list((gate/"grants").glob("*.json")),denied.stderr[-4000:]
            result.append(dict(language=language,rejected=flag,exit=denied.returncode,supervisor=False))
    assert all(witnesses[path]==digest(Path(path)) for path in witnesses)
    print(json.dumps(dict(mode=mode,subjects=witnesses,cases=result)))


{"verify":verify,"child":child}[sys.argv[1]]()
