"""🧪 Exercise public nested generic capacity on a physically measured private disk scope."""
from pathlib import Path
import hashlib
import json
import os
import re
import signal
import subprocess
import sys
import tempfile
import time

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
source=Path(os.environ.get("SEMIO_DISK_PROOF_SOURCE",Path.cwd())).resolve()
host=source/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity"
def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream,"sha256").hexdigest()
def rows(gate):
    return [json.loads(path.read_bytes()) for path in (gate/"grants").glob("*.json")]
def atomic(path,value):
    pending=path.with_suffix(".pending")
    pending.write_text(json.dumps(value))
    pending.replace(path)
def profile_groups(text):
    groups={}
    for pid,body in re.findall(r"(?ms)^#repo-profile\tversion=1\tpid=(\d+)\tunit=ms\n(.*?)^#total",text):
        groups[int(pid)]=groups.get(int(pid),"")+body
    return groups
def expect_parent(gate,grant):
    assert [row["id"] for row in rows(gate)]==[grant],rows(gate)
    assert not list((gate/"queue").glob("*.json"))
def child():
    gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"])
    grant=os.environ["SEMIO_HOST_CAPACITY_GRANT"]
    expect_parent(gate,grant)
    assert rows(gate)[0]["reservedMegabytes"]==int(sys.argv[3])
    assert os.environ.get("SEMIO_SCHEDULED_JOB")
    Path(sys.argv[2]).write_text(grant)
    print(grant)
    sys.exit(7)
def cases(cli,language,gate,grant,current,environment):
    def stable_grant():
        if grant is not None:
            expect_parent(gate,grant)
        else:
            assert not rows(gate) and not list((gate/"queue").glob("*.json"))
    stable_grant()
    cache=current/".🧬semio/🦑️repo/⚡️cache"
    cache.mkdir(parents=True)
    budget=cache/"🎚️machine-budget.json"
    corpus=json.loads((host/"💽️disk/🧪️tests/admission.json").read_bytes())
    messages=json.loads((host/"🧹️disk-watermark/🧬️schema/🔣️.json").read_bytes())["$defs"]["Messages"]["const"]["messages"]
    warden=gate/"warden"
    warden.mkdir(exist_ok=True)
    stats=os.statvfs(current)
    threshold=stats.f_bavail*stats.f_frsize+1024**3
    total=stats.f_blocks*stats.f_frsize
    assert 0<threshold<total*0.35,(threshold,total)
    outcomes=[]
    for mode,cancel in (("observe",False),("disabled",True)):
        value=corpus["state"]
        value.update(atMs=time.time_ns()//1000000,mode="observe" if mode=="observe" else "enforce",enabled=mode!="disabled")
        atomic(warden/"disk-watermark.json",value)
        override={"hard":{"bytes":threshold,"percent":40},"soft":{"bytes":total,"percent":45}}
        atomic(budget,{"diskWatermarks":override})
        marker=current/(mode+".child")
        out_path=current/(mode+".stdout")
        err_path=current/(mode+".stderr")
        command=[cli,"--repo",str(source),"--lang="+language,"capacity","run","--memory=32","--cpu=1","--",
                 sys.executable,str(Path(__file__).resolve()),"child",str(marker),"64" if grant is not None else "32"]
        with out_path.open("wb") as out,err_path.open("wb") as err:
            with subprocess.Popen(command,cwd=current,env=environment,stdout=out,stderr=err,start_new_session=True) as process:
                try:
                    started=time.monotonic()
                    while messages["progress.observing"][language] not in err_path.read_text() and process.poll() is None and time.monotonic()-started<10:
                        time.sleep(0.02)
                    diagnostics=err_path.read_text()
                    assert messages["progress.observing"][language] in diagnostics,(process.returncode,diagnostics[-10000:])
                    assert process.poll() is None and not marker.exists() and out_path.stat().st_size==0
                    stable_grant()
                    change=time.monotonic()
                    if cancel:
                        process.send_signal(signal.SIGINT)
                    else:
                        override["hard"]["bytes"]=1048576
                        atomic(budget,{"diskWatermarks":override})
                    try:
                        code=process.wait(timeout=14)
                    except subprocess.TimeoutExpired as failure:
                        raise AssertionError((mode,language,err_path.read_text()[-10000:])) from failure
                    elapsed=int((time.monotonic()-change)*1000)
                finally:
                    if process.poll() is None:
                        os.killpg(process.pid,signal.SIGTERM)
                        process.wait(timeout=5)
        stderr=err_path.read_text()
        groups=profile_groups(stderr)
        retained=environment.get("SEMIO_NATIVE_STORAGE_BACKEND")=="directory-partition"
        if retained:
            native_pid,active=process.pid,groups.get(process.pid,"")
            assert "capacity.native.disk-wait" not in stderr and "door.runtime" in active,(mode,groups,stderr[-10000:])
        elif grant is None:
            native=[(pid,body) for pid,body in groups.items() if "capacity.native.disk-wait" in body]
            assert len(native)==1,(mode,groups,stderr[-10000:])
            native_pid,active=native[0]
            assert "capacity.native.scheduler" in active
        else:
            native_pid,active=process.pid,groups.get(process.pid,"")
        if not retained:
            assert active and "door.runtime" not in active,(mode,active,stderr[-10000:])
        phase="capacity.native.disk-wait" in active
        if not retained:
            if environment.get("SEMIO_DISK_TEST_BEFORE_PROFILE")!="1":
                assert phase,(mode,active,stderr[-10000:])
            else:
                assert elapsed<3000,(mode,elapsed,stderr[-10000:])
        if not cancel and grant is not None:
            assert "capacity.native.inherited-schedule" in active,(mode,active)
        if cancel:
            assert code==130 and not marker.exists() and out_path.read_bytes()==b"",(code,stderr[-5000:])
        else:
            issued=marker.read_text()
            assert code==7 and issued and (grant is None or grant==issued) and out_path.read_text()==issued+"\n",(code,stderr[-5000:])
            assert messages["waitDone"][language].split("{",1)[0].strip() in stderr
        stable_grant()
        outcomes.append({"mode":mode,"exit":code,"elapsedAfterSignalOrChangeMs":elapsed,"nativePid":native_pid,"diskPhase":phase,"inheritedGrant":grant,"launched":marker.exists()})
    return {"language":language,"cases":outcomes}
def outer():
    cli,language=sys.argv[2:4]
    gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"])
    grant=os.environ["SEMIO_HOST_CAPACITY_GRANT"]
    print(json.dumps(cases(cli,language,gate,grant,Path.cwd(),dict(os.environ))))
    sys.exit(7)
if sys.argv[1]=="child":
    child()
if sys.argv[1]=="outer":
    outer()
assert sys.argv[1]=="verify"
cli,actor=[Path(value).resolve(strict=True) for value in sys.argv[2:4]]
expected={str(value):digest(value) for value in (cli,actor)}
pre_profile="--pre-profile-reference" in sys.argv[4:]
if pre_profile:
    assert expected[str(cli)]=="9f3a8d3f6caadebc7d420699926fe0313e276c4f3c3e3b238c601c9714fc2bfd"
results=[]
with tempfile.TemporaryDirectory(prefix="native-disk-",dir=generated) as scratch:
    for language in ("en","de"):
        current=Path(scratch)/language
        current.mkdir()
        gate=current/"gate"
        subprocess.run([actor,"--init",gate],check=True)
        cas=current/"cas"
        cas.mkdir()
        env={k:v for k,v in os.environ.items() if not k.startswith(("SEMIO_HOST_CAPACITY_","SEMIO_NATIVE_STORAGE_")) and
             k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY","SEMIO_MACHINE_STATE_DIRECTORY")}
        env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(current/"scheduler"),
                   SEMIO_LANGUAGE=language,SEMIO_REPO_PROFILE="1",SEMIO_CAS_ROOT=str(cas),SEMIO_DISK_PROOF_SOURCE=str(source),
                   SEMIO_DISK_TEST_BEFORE_PROFILE="1" if pre_profile else "0")
        if "--retained-top-level" in sys.argv[4:]:
            env["SEMIO_NATIVE_STORAGE_BACKEND"]="directory-partition"
            results.append(cases(str(cli),language,gate,None,current,env))
            continue
        if "--top-level" in sys.argv[4:]:
            results.append(cases(str(cli),language,gate,None,current,env))
            continue
        cli_prefix=[str(cli),"--repo",str(source),"--lang="+language]
        process=subprocess.run([*cli_prefix,"capacity","run","--memory=64","--cpu=1","--",*cli_prefix,
                                "tools","exec","--light","python","--",str(Path(__file__).resolve()),"outer",str(cli),language],
                               cwd=current,env=env,capture_output=True,text=True,timeout=70)
        assert process.returncode==7,(language,process.returncode,process.stdout,process.stderr[-14000:])
        results.append(json.loads(process.stdout))
        assert not rows(gate) and not list((gate/"queue").glob("*.json"))
assert expected=={str(value):digest(value) for value in (cli,actor)}
print(json.dumps({"version":1,"subjects":expected,"results":results}))
