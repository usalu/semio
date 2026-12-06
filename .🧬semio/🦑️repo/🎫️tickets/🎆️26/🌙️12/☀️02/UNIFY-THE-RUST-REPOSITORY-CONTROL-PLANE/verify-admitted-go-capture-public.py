"""📸 Verify actual Go capture and probe using one native physical tool grant."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from verify_admitted_go_support import fixture


def capturing(argv,flags=()):
    index=argv.index("exec")+1
    return [*argv[:index],"--capture-tool-v1",*flags,*argv[index:]]


def paired(base,work):
    cases=[]
    expected=subprocess.check_output([fixture.predecessor,"--repo",fixture.root,"--lang=en","tools","exec","go","--","version"],
                                     cwd=fixture.root,timeout=20,stderr=subprocess.DEVNULL).decode().strip()
    for locale in ("en","de"):
        for name,args,flags,status in (
            ("capture",["env","GOOS","GOARCH"],[],0),
            ("probe",["env","GOOS"],["--expect-tool-probe="+expected],0),
            ("first-line",["env","GOARCH"],["--expect-tool-probe-line="+expected],0),
            ("child-status",["env","-invalid"],["--expect-tool-probe="+expected],2),
            ("refused-probe",["env","-w","GOPROXY=off"],["--expect-tool-probe=unmatched Go receipt"],None),
        ):
            observations=[]
            case=locale+"-"+name
            for cli,marked in ((fixture.predecessor,False),(fixture.candidate,True)):
                scope=base/(case+("-native" if marked else "-retained"))
                gate,env=fixture.prepare(scope,locale,marked)
                expected_file=scope/"goenv"
                env.update(GOENV=str(expected_file),GOMAXPROCS="7")
                command=capturing(fixture.argv(cli,locale,"go",args,work),flags)
                result=subprocess.run(command,cwd=fixture.root,env=env,capture_output=True,timeout=30)
                assert result.returncode==(1 if status is None else 0),(case,marked,result.returncode,result.stdout,result.stderr[-7000:])
                assert not expected_file.exists(),expected_file
                assert (b"tools.exec.native-admitted" in result.stderr)==marked,(case,marked,result.stderr[-7000:])
                assert (b"door.runtime" in result.stderr)==(not marked),(case,result.stderr[-7000:])
                assert result.stderr.count(b"[tools] go ")>=1,result.stderr[-5000:]
                assert result.stderr.count(b"512 MB reserv")==1,result.stderr[-5000:]
                if status is None:
                    assert not result.stdout
                    receipt=None
                else:
                    receipt=json.loads(result.stdout)
                    assert receipt["status"]==status and receipt["signal"] is None,receipt
                    if status==2:
                        assert "flag provided but not defined: -invalid" in receipt["stderr"],receipt
                run=fixture.check_record(result.stderr,result.returncode,result.stdout if marked else b"")
                fixture.check_clean(gate,env)
                observations.append((receipt, run))
            assert observations[0][0]==observations[1][0],(case,observations)
            cases.append({"case":case,"receipt":observations[1][0],"run":observations[1][1]})
    return cases


def bounded(scope,work):
    gate,env=fixture.prepare(scope,"en",True)
    env["GOPATH"]=":".join(["/tmp/owned-go-overflow"]*4800)
    command=capturing(fixture.argv(fixture.candidate,"en","go",["env","GOPATH","GOPATH","GOPATH"],work))
    result=subprocess.run(command,cwd=fixture.root,env=env,capture_output=True,timeout=30)
    assert result.returncode==1 and not result.stdout,(result.returncode,result.stdout[:300],result.stderr[-7000:])
    assert b"262144" in result.stderr and b"tools.exec.native-admitted" in result.stderr,result.stderr[-7000:]
    fixture.check_clean(gate,env)
    return {"case":"physical-output-bound","exit":1,"run":fixture.check_record(result.stderr,1)}


def inherited(scope,work):
    gate,env=fixture.prepare(scope,"de",True)
    inner=capturing(fixture.argv(fixture.candidate,"de","go",["env","GOOS"],work))
    outer=[fixture.candidate,"--repo",fixture.root,"--lang=de","capacity","run","--memory=640","--",*inner]
    result=subprocess.run(outer,cwd=fixture.root,env=env,capture_output=True,timeout=30)
    assert result.returncode==0,(result.returncode,result.stdout,result.stderr[-7000:])
    receipt=json.loads(result.stdout)
    assert receipt["status"]==0 and receipt["stdout"].strip()==sys.platform,receipt
    assert b"tools.exec.native-admitted" in result.stderr and b"door.runtime" not in result.stderr,result.stderr[-7000:]
    assert b"512 MB reserv" not in result.stderr
    events=[json.loads(line)["e"] for line in (Path(env["SEMIO_SCHEDULER_DIRECTORY"])/"log.ndjson").read_bytes().splitlines()]
    assert len([event for event in events if event["type"]=="submitted"])==1,events
    assert not list((gate/"grants").glob("*.json")) and not list((gate/"queue").glob("*.json"))
    return {"case":"native-inherited-capture","receipt":receipt,"run":fixture.check_record(result.stderr,0,result.stdout)}


with tempfile.TemporaryDirectory(prefix="tool-go-cap-",dir=fixture.generated) as folder:
    base=Path(folder)
    work=base/"work"
    work.mkdir()
    (work/"go.mod").write_text("module example.test/admitted-capture\n\ngo 1.25.0\n")
    observed=paired(base,work)
    observed.append(inherited(base/"inherited",work))
    observed.append(bounded(base/"bounded",work))
    observed.append(fixture.cancel(base/"cancel-probe",work,lambda argv:capturing(argv,["--expect-tool-probe=unavailable while stopped"]),1))
    observed.append(fixture.cancel(base/"cancel-main",work,capturing,7))
    observed.append(fixture.cancel(base/"timed-probe",work,lambda argv:capturing(argv,["--expect-tool-probe=unavailable while stopped"]),1,probe_deadline=True))
    print(json.dumps({"candidate":fixture.digest(fixture.candidate),"cases":observed}))
