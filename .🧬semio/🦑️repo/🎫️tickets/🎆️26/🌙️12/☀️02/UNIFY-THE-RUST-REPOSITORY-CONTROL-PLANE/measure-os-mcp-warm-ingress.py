"""⏱️ Measure exact public OS MCP warming initialization in private client sessions."""

import json
import os
from pathlib import Path
import selectors
import statistics
import subprocess
import sys
import tempfile
import time

def one(binary, OS_backend, root, scratch, fixture, selected, index, mode, ready):
    with (scratch/f"{selected}-{index}.stderr").open("xb") as diagnostics:
        started=time.perf_counter()
        env=dict(os.environ,SEMIO_LANGUAGE="en",SEMIO_OS_MCP_BIN=str(OS_backend))
        for name in ("SEMIO_AGENT_SESSION", "SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_REPO_PROFILE"):
            env.pop(name,None)
        if mode is not None:env["SEMIO_BUILD_MODE"]=mode
        child=subprocess.Popen([binary,"dev","mcp","stdio","os"],cwd=root,env=env,
            stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=diagnostics,start_new_session=True)
        try:
            request=json.dumps(fixture["request"],separators=(",",":")).encode()+b"\n"
            child.stdin.write(request)
            child.stdin.flush()
            with selectors.DefaultSelector() as selection:
                selection.register(child.stdout,selectors.EVENT_READ)
                output=bytearray()
                due=time.monotonic()+15
                def next_frame():
                    while b"\n" not in output and len(output)<1_000_000:
                        if not selection.select(max(0,due-time.monotonic())):
                            raise TimeoutError("public warm OS MCP did not answer the bounded request")
                        chunk=os.read(child.stdout.fileno(),min(4096,1_000_000-len(output)))
                        if not chunk:
                            raise ValueError(f"public warm OS MCP closed before its response ({child.poll()})")
                        output.extend(chunk)
                    end=output.index(b"\n")
                    value=json.loads(output[:end]);del output[:end+1]
                    return value
                reply=next_frame()
                assert reply==fixture["reply"], reply
                wall=(time.perf_counter()-started)*1000
                ready_ms=None
                if ready:
                    child.stdin.write(b'{"jsonrpc":"2.0","method":"notifications/initialized"}\n{"jsonrpc":"2.0","id":9,"method":"tools/list"}\n')
                    child.stdin.flush()
                    for _ in range(32):
                        reply=next_frame()
                        if reply.get("id")==9:
                            assert len(reply["result"]["tools"])>0
                            ready_ms=(time.perf_counter()-started)*1000
                            break
                    assert ready_ms is not None
            status=subprocess.run(["/bin/ps","-o","rss=","-p",str(child.pid)],capture_output=True,check=True)
            rss=int(status.stdout.strip())
            child.stdin.close()
            assert child.wait(timeout=10)==0
            return {"wallMs":wall,"readyMs":ready_ms,"residentKiB":rss}
        finally:
            if child.poll() is None:
                child.terminate()
                try:
                    child.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait(timeout=2)

def main():
    root=Path(sys.argv[1]).resolve(strict=True)
    backend=Path(sys.argv[2]).resolve(strict=True)
    runs=int(sys.argv[3])
    assert 1<=runs<=15
    compare_same="--same-binary" in sys.argv[4:]
    ready="--ready" in sys.argv[4:]
    subjects=[Path(arg).resolve(strict=True) for arg in sys.argv[4:] if not arg.startswith("--")]
    if compare_same:
        assert len(subjects)==1
        subjects*=2
    modes=["prototype",None] if compare_same else [None]*len(subjects)
    fixture_path=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🧪️tests/🔣️.json"
    vectors=json.loads(fixture_path.read_bytes())["replies"]
    fixture=next(row for row in vectors if row["name"]=="initialize-echoes-the-requested-version")
    generated=Path(__file__).resolve().parent/"🗑️generated"
    scratch=Path(tempfile.mkdtemp(prefix="mcp-warm-probe-",dir=generated))
    measurements=[[] for _ in subjects]
    for index in range(runs):
        order=range(len(subjects)) if index%2==0 else reversed(range(len(subjects)))
        for selected in order:
            measurements[selected].append(one(subjects[selected],backend,root,scratch,fixture,selected,index,modes[selected],ready))
    for subject,mode,rows in zip(subjects,modes,measurements,strict=True):
        wall=[sample["wallMs"] for sample in rows]
        readiness=[row["readyMs"] for row in rows] if ready else []
        print(json.dumps({"binary":str(subject),"buildMode":mode,"samples":rows,"wallMedianMs":statistics.median(wall),"wallRangeMs":[min(wall),max(wall)],
            "readyMedianMs":statistics.median(readiness) if readiness else None,
            "residentMedianKiB":statistics.median(row["residentKiB"] for row in rows),"diagnostics":str(scratch)}))

if __name__=="__main__":
    main()
