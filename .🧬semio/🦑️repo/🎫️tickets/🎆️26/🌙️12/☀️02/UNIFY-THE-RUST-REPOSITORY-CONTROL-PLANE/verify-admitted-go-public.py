"""🐹 Qualifies normal registered Go queries and a live cancellation on actual gate owners."""
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import threading
import time

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
root=next(parent for parent in ticket.parents if (parent/"Cargo.toml").is_file())
candidate,predecessor,initializer=(Path(value).resolve(strict=True) for value in sys.argv[1:4])

def digest(subject):
    current=hashlib.sha256()
    with subject.open("rb") as stream:
        for chunk in iter(lambda:stream.read(1024*1024),b""):
            current.update(chunk)
    return current.hexdigest()

def prepare(scope,locale,marked):
    scope.mkdir()
    gate=scope/"gate"
    if marked:
        subprocess.run([initializer,"--init",gate],check=True,capture_output=True,timeout=10)
    excluded={"SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULER_DIRECTORY","SEMIO_SCHEDULED_JOB",
              "SEMIO_TOOL_REPO","SEMIO_REPO_BINARY","SEMIO_SCRIPT_PROCESS_INVOCATION"}
    env={name:value for name,value in os.environ.items() if not name.startswith("SEMIO_HOST_CAPACITY_") and name not in excluded}
    env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/"sched"),
               SEMIO_REPO_PROFILE="1",SEMIO_LANGUAGE=locale,GOTOOLCHAIN="local",
               GOCACHE=str(scope/"go-cache"),GOPATH=str(scope.parent/"literal Go path Größe"),GOENV="off")
    return gate,env

def argv(cli,locale,tool,args,cwd=None):
    command=[cli,"--repo",root,"--lang="+locale,"tools","exec",tool]
    if cwd:
        command.append("--cwd="+str(cwd))
    return [*command,"--",*args]

def check_clean(gate,env):
    for folder in ("queue","grants"):
        assert not list((gate/folder).glob("*.json")),(gate,folder)
    assert not (Path(env["SEMIO_SCHEDULER_DIRECTORY"])/"log.ndjson").exists()

def check_record(stderr,code,child_stdout=b"",child_stderr=b""):
    record=re.findall(rb"^Run (\S+): output and log",stderr,re.MULTILINE)
    assert len(record)==1,stderr[-6000:]
    run=root/".cache/f/runs"/record[0].decode()/"run.json"
    assert re.search(rb'"exitCode"\s*:\s*'+str(code).encode()+rb'\b',run.read_bytes()),run
    output=run.with_name("output.log").read_bytes()
    assert child_stdout in output and child_stderr in output,(run,output[-2000:])
    return record[0].decode()

def owned_go(gate):
    grants=[json.loads(path.read_bytes()) for path in (gate/"grants").glob("*.json")]
    assert len(grants)==1,grants
    grant=grants[0]
    assert grant["operation"]=="tool-query" and grant["reservedMegabytes"]==512 and grant["jobs"]==1,grant
    assert "retainReservation" not in grant,grant
    return grant

def observe_go_child(owner):
    snapshot=subprocess.check_output(["/bin/ps","-ax","-o","pid=","-o","ppid=","-o","comm="],text=True,timeout=3)
    for line in snapshot.splitlines():
        parts=line.split(maxsplit=2)
        if len(parts)==3 and int(parts[1])==owner and Path(parts[2]).name in ("go","go.exe"):
            return int(parts[0])
    return None

def cancel(scope,work,wrap=lambda argv:argv,go_jobs=None,probe_deadline=False):
    arrival=threading.Event()
    release=threading.Event()
    requests=[]
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            requests.append(self.path)
            arrival.set()
            release.wait(20)
        def log_message(self,*_unused):
            pass
    gate,env=prepare(scope,"en",True)
    module=work/"go.mod"
    before=module.read_bytes()
    module.write_text("module example.test/admitted-query\n\ngo 1.99.0\n")
    with ThreadingHTTPServer(("127.0.0.1",0),Handler) as server:
        server.daemon_threads=True
        monitor=threading.Thread(target=server.serve_forever,daemon=True)
        monitor.start()
        env.update(GOTOOLCHAIN="go1.99.0",GOPROXY=f"http://127.0.0.1:{server.server_port}",
                   GOSUMDB="off",GOMODCACHE=str(scope/"mods"),GOMAXPROCS="7")
        command=wrap(argv(candidate,"en","go",["version"],work))
        try:
            with subprocess.Popen(command,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE) as run:
                try:
                    deadline=time.monotonic()+15
                    while not arrival.wait(0.03) and run.poll() is None and time.monotonic()<deadline:
                        pass
                    if not arrival.is_set():
                        run.terminate()
                        out,err=run.communicate(timeout=5)
                        raise AssertionError((out,err[-6000:]))
                    assert run.poll() is None
                    assert requests and "golang.org/toolchain" in requests[0],requests
                    actual=owned_go(gate)
                    operating=observe_go_child(run.pid)
                    assert operating is not None,actual
                    if go_jobs is not None:
                        observed=subprocess.check_output(["/bin/ps","eww","-p",str(operating),"-o","command="],timeout=3)
                        assigned=re.findall(rb"\bGOMAXPROCS=([0-9]+)(?:\s|$)",observed)
                        assert assigned==[str(go_jobs).encode()],assigned
                    if probe_deadline:
                        out,err=run.communicate(timeout=14)
                        assert run.returncode==1 and b"SIGTERM" in err,(run.returncode,out,err[-7000:])
                        case="probe-deadline"
                    else:
                        run.send_signal(signal.SIGINT)
                        out,err=run.communicate(timeout=8)
                        assert run.returncode==130,(run.returncode,out,err[-7000:])
                        case="cancel-live-go"
                    assert not out
                    assert b"tools.exec.native-admitted" in err and b"door.runtime" not in err,err[-7000:]
                    receipt=check_record(err,run.returncode)
                    check_clean(gate,env)
                    assert observe_go_child(run.pid) is None
                    return {"case":case,"exit":run.returncode,"operation":actual["operation"],"reserve":actual["reservedMegabytes"],
                            "request":requests[0],"childPid":operating,"run":receipt,"GOMAXPROCS":go_jobs}
                finally:
                    if run.poll() is None:
                        run.kill()
        finally:
            release.set()
            server.shutdown()
            monitor.join(timeout=3)
            module.write_bytes(before)

def inherited(scope,work):
    gate,env=prepare(scope,"de",True)
    inner=argv(candidate,"de","go",["version"],work)
    caller=[candidate,"--repo",root,"--lang=de","capacity","run","--memory=640","--",*inner]
    run=subprocess.run(caller,cwd=root,env=env,capture_output=True,timeout=30)
    assert run.returncode==0 and run.stdout.startswith(b"go version "),(run.returncode,run.stdout,run.stderr[-5500:])
    assert b"tools.exec.native-admitted" in run.stderr and b"door.runtime" not in run.stderr,run.stderr[-5500:]
    assert b"512 MB reserv" not in run.stderr,run.stderr[-5500:]
    events=[json.loads(line)["e"] for line in (Path(env["SEMIO_SCHEDULER_DIRECTORY"])/"log.ndjson").read_bytes().splitlines()]
    assert len([event for event in events if event["type"]=="submitted"])==1,events
    for folder in ("queue","grants"):
        assert not list((gate/folder).glob("*.json")),(gate,folder)
    return {"case":"native-inherited","exit":0,"run":check_record(run.stderr,0,run.stdout),"schedulerJobs":1}

def ordinary_matrix():
    before=digest(candidate)
    results=[]
    with tempfile.TemporaryDirectory(prefix="tool-go-",dir=generated) as scratch:
        base=Path(scratch)
        work=base/"work"
        work.mkdir()
        (work/"go.mod").write_text("module example.test/admitted-query\n\ngo 1.25.0\n")
        for language in ("en","de"):
            for name,tool,args in (("version","go",["version"]),("env","go",["env","GOPATH","GOMOD","GOMAXPROCS"]),
                                   ("alias","go.exe",["version"]),("invalid","go",["env","-invalid"])):
                case=language+"-"+name
                outcomes=[]
                for cli,marked in ((predecessor,False),(candidate,True)):
                    gate,env=prepare(base/(case+("-marked" if marked else "-retained")),language,marked)
                    start=time.monotonic()
                    command=argv(cli,language,tool,args,work)
                    run=subprocess.run(command,cwd=root,env=env,capture_output=True,timeout=30)
                    outcomes.append((run,round((time.monotonic()-start)*1000,1)))
                    expected=0 if name!="invalid" else 2
                    assert run.returncode==expected,(case,marked,run.returncode,run.stdout,run.stderr[-5500:])
                    assert (b"tools.exec.native-admitted" in run.stderr)==marked,(case,run.stderr[-5500:])
                    assert (b"door.runtime" in run.stderr)==(not marked),(case,run.stderr[-5500:])
                    assert b"512 MB reserv" in run.stderr,(case,run.stderr[-5500:])
                    receipt=check_record(run.stderr,expected,run.stdout,b"flag provided but not defined: -invalid" if name=="invalid" else b"")
                    check_clean(gate,env)
                assert outcomes[0][0].stdout==outcomes[1][0].stdout,case
                if name=="invalid":
                    assert b"-invalid" in outcomes[1][0].stderr and b"-invalid" in outcomes[0][0].stderr
                results.append({"case":case,"exit":expected,"stdout":outcomes[1][0].stdout.decode(),
                                "retainedMs":outcomes[0][1],"nativeMs":outcomes[1][1],"run":receipt})
        results.append(inherited(base/"inherited",work))
        results.append(cancel(base/"cancel",work))
    assert digest(candidate)==before
    print(json.dumps({"candidate":before,"retained":digest(predecessor),"cases":results}))

if __name__=="__main__":
    ordinary_matrix()
