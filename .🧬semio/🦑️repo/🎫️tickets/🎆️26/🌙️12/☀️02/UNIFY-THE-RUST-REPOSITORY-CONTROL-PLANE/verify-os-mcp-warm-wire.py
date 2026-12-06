"""📡 Compare the public stdio launcher before and after the private warm handoff."""
import json
import os
from pathlib import Path
import selectors
import signal
import subprocess
import sys
import tempfile
import time

INIT={"jsonrpc":"2.0","id":"initial-é","method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"public-wire-proof","version":"1"}}}
DONE={"jsonrpc":"2.0","method":"notifications/initialized"}
LIST={"jsonrpc":"2.0","id":"discover","method":"tools/list"}
PING={"jsonrpc":"2.0","id":"ping","method":"ping"}
def frame(row):
    return json.dumps(row,ensure_ascii=False,separators=(",",":")).encode()+b"\n"

def serve(binary, root, backend, mode, scratch, name, edition):
    argv=[str(binary),"dev","mcp","stdio","os"]
    environment=dict(os.environ,SEMIO_LANGUAGE="en",SEMIO_OS_MCP_BIN=str(backend))
    for key in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_AGENT_SESSION","SEMIO_REPO_PROFILE","SEMIO_BUILD_MODE","SEMIO_PLUGIN_CATALOG"):
        environment.pop(key,None)
    if mode is not None:
        environment["SEMIO_BUILD_MODE"]=mode
    if name=="wrong-root":
        argv=[str(binary),"--repo",str(scratch/"missing"),*argv[1:]]
    if name in ("denied","unavailable","invalid-executable","missing-interpreter","immediate-exit","silent-backend","replaced-backend"):
        environment["SEMIO_OS_MCP_BIN"]=str(scratch/(name+"-os"))
    if name=="wrong-architecture":
        environment["SEMIO_OS_MCP_BIN"]=os.environ["SEMIO_PROOF_WRONG_ARCH"]
    if name in ("native-profile","fragment","replaced-backend"):
        environment["SEMIO_REPO_PROFILE"]="json"
    with (scratch/f"{edition}-{name}.stderr").open("xb") as diagnostics:
        child=subprocess.Popen(argv,cwd=root,env=environment,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=diagnostics,start_new_session=True)
        try:
            batch=frame(INIT)+frame(DONE)+frame(PING)+frame(LIST)
            sequential=name in ("invalid-executable","missing-interpreter","immediate-exit","wrong-architecture")
            sent_ping=False
            sent_list=False
            if sequential:
                child.stdin.write(frame(INIT));child.stdin.flush()
            elif name=="eof":
                child.stdin.close()
            elif name=="fragment":
                pivot=batch.index("é".encode())+1
                child.stdin.write(batch[:pivot]);child.stdin.flush();time.sleep(.2)
                child.stdin.write(batch[pivot:]);child.stdin.flush()
            elif name=="replaced-backend":
                child.stdin.write(batch);child.stdin.flush()
                due=time.monotonic()+3
                while time.monotonic()<due:
                    command=subprocess.run(["/bin/ps","-o","comm=","-p",str(child.pid)],capture_output=True).stdout
                    if command.strip().endswith(b"/bun"):break
                    time.sleep(.005)
                else:raise TimeoutError("public launcher did not hand off to its retained owner")
                replacement=scratch/"replacement"
                replacement.write_text("#!/bin/sh\nexit 0\n");replacement.chmod(0o400)
                replacement.replace(scratch/"replaced-backend-os")
            else:
                child.stdin.write(batch);child.stdin.flush()
            output=bytearray()
            with selectors.DefaultSelector() as selector:
                selector.register(child.stdout,selectors.EVENT_READ)
                until=time.monotonic()+7
                while time.monotonic()<until:
                    if not selector.select(max(0,until-time.monotonic())):break
                    more=os.read(child.stdout.fileno(),8192)
                    if not more:break
                    output.extend(more)
                    if len(output)>2_000_000:raise ValueError("unbounded public output")
                    if sequential and not sent_ping and b'"id":"initial-' in output:
                        sent_ping=True
                        child.stdin.write(frame(PING));child.stdin.flush()
                    if sequential and not sent_list and b'"id":"ping"' in output:
                        sent_list=True
                        child.stdin.write(frame(DONE)+frame(LIST));child.stdin.flush()
                    if name=="silent-backend" and b'"initial-' in output and b'"id":"ping"' in output:
                        cancelled_at=time.monotonic()
                        child.send_signal(signal.SIGINT)
                        code=child.wait(timeout=3)
                        assert code in (0,130,143,-signal.SIGINT) and time.monotonic()-cancelled_at<3, code
                        continue
                    if b'"id":"discover"' in output or child.poll() is not None:
                        if not child.stdin.closed:child.stdin.close()
            if not child.stdin.closed:
                child.stdin.close()
            code=child.wait(timeout=12)
        finally:
            if child.poll() is None:
                child.terminate()
                try:child.wait(timeout=3)
                except subprocess.TimeoutExpired:child.kill();child.wait(timeout=2)
    if output and not output.endswith(b"\n"):
        raise ValueError(f"{name}: truncated MCP stdout")
    rows=[json.loads(line) for line in output.splitlines()]
    offers=[row["result"] for row in rows if row.get("id")==INIT["id"] and "result" in row]
    errors=[{"id":row["id"],"error":row["error"]} for row in rows if row.get("id") in (INIT["id"],LIST["id"],PING["id"]) and "error" in row]
    refused=[row["error"]["code"] for row in errors]
    tool_pages=[row["result"]["tools"] for row in rows if row.get("id")==LIST["id"] and "result" in row]
    pongs=[row["result"] for row in rows if row.get("id")==PING["id"] and "result" in row]
    diagnostic=(scratch/f"{edition}-{name}.stderr").read_text(errors="replace")
    profile="workspace.os-mcp.warm-prelude" in diagnostic
    serialized=any(line.startswith(b'{"id":"initial-') for line in output.splitlines())
    assert len(offers)<=1 and len(tool_pages)<=1 and len(pongs)<=1
    return {"code":code,"initialize":offers,"refused":refused,"errors":errors,"tools":sorted(tool["name"] for page in tool_pages for tool in page),"pongs":pongs},profile,serialized

def blocked_output(binary, root, scratch, edition):
    witness=scratch/f"blocked-{edition}.ready"
    backend=scratch/"blocked-os"
    if not backend.exists():
        backend.write_text('#!/bin/sh\nprintf "%s\\n" "$$" > "$SEMIO_PROOF_WIRE_READY"\nexec /bin/sleep 120\n')
        backend.chmod(0o500)
    environment=dict(os.environ,SEMIO_LANGUAGE="en",SEMIO_OS_MCP_BIN=str(backend),SEMIO_PROOF_WIRE_READY=str(witness))
    for name in ("SEMIO_BUILD_MODE","SEMIO_PLUGIN_CATALOG","SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_AGENT_SESSION"):
        environment.pop(name,None)
    consumer,producer=os.pipe()
    try:
        os.set_blocking(producer,False)
        while True:
            try:os.write(producer,b"x"*4096)
            except BlockingIOError:break
        os.set_blocking(producer,True)
        with (scratch/f"{edition}-blocked.stderr").open("xb") as diagnostics:
            child=subprocess.Popen([binary,"dev","mcp","stdio","os"],cwd=root,env=environment,
                stdin=subprocess.PIPE,stdout=producer,stderr=diagnostics,start_new_session=True)
            try:
                child.stdin.write(frame(INIT)+frame(DONE)+frame(LIST));child.stdin.flush()
                due=time.monotonic()+8
                while not witness.is_file() and time.monotonic()<due and child.poll() is None:time.sleep(.01)
                assert witness.is_file(), "native backend did not start while stdout was withheld"
                server=int(witness.read_text())
                began=time.monotonic()
                child.send_signal(signal.SIGINT)
                code=child.wait(timeout=3)
                milliseconds=(time.monotonic()-began)*1000
                remaining=subprocess.run(["/bin/ps","-o","ppid=","-p",str(server)],capture_output=True,check=False).stdout.strip()
                assert not remaining, "owned OS backend survived interrupted blocked stdout"
                return code,milliseconds
            finally:
                child.stdin.close()
                if child.poll() is None:child.kill();child.wait(timeout=2)
    finally:
        os.close(producer);os.close(consumer)

def main():
    root,backend,*subjects=map(Path,sys.argv[1:])
    generated=Path(__file__).resolve().parent/"🗑️generated"
    scratch=Path(tempfile.mkdtemp(prefix="mcp-warm-wire-",dir=generated))
    for name,text,permissions in [
        ("denied-os","#!/bin/sh\nexit 1\n",0o400),
        ("invalid-executable-os","this-is-not-an-executable-file\n",0o500),
        ("missing-interpreter-os","#!/semio-absent-fixture/interpreter\n",0o500),
        ("immediate-exit-os","#!/bin/sh\nexit 7\n",0o500),
        ("silent-backend-os","#!/bin/sh\nexec /bin/sleep 120\n",0o500),
    ]:
        path=scratch/name;path.write_text(text);path.chmod(permissions)
    cases=[("batch",None),("fragment",None),("native-profile",None),("unavailable",None),("denied",None),
           ("invalid-mode","invalid"),("wrong-root",None),("eof",None),("invalid-executable",None),
           ("missing-interpreter",None),("immediate-exit",None),("replaced-backend",None),("silent-backend",None)]
    if os.environ.get("SEMIO_PROOF_WRONG_ARCH"):cases.append(("wrong-architecture",None))
    for name,mode in cases:
        results=[]
        for index,binary in enumerate(subjects):
            if name=="replaced-backend":
                path=scratch/"replaced-backend-os"
                path.unlink(missing_ok=True)
                path.symlink_to(backend)
            result,native,projected=serve(binary,root,backend,mode,scratch,name,index)
            results.append(result)
            print(json.dumps({"case":name,"edition":index,"nativePhase":native,"nativeResponse":projected,"exit":result["code"],
                "initialize":len(result["initialize"]),"refused":result["refused"],"tools":len(result["tools"]),"pongs":len(result["pongs"]),
                "diagnostics":str(scratch/f"{index}-{name}.stderr")}),flush=True)
            if name=="native-profile":
                assert native==(index!=0) and projected==(index!=0), "positive case must use the admitted native response"
            if name=="replaced-backend" and index!=0:
                assert native and not projected, "the admitted stage must reject an independently replaced backend"
        assert all(result==results[0] for result in results[1:]),name
    exits=[]
    for index,binary in enumerate(subjects):
        code,milliseconds=blocked_output(binary,root,scratch,index)
        exits.append(code)
        print(json.dumps({"case":"blocked-stdout","edition":index,"exit":code,"cancellationMs":milliseconds}),flush=True)
    assert exits==[130]*len(subjects)

if __name__=="__main__":
    main()
