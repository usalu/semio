"""🌊 Verify the native fleet stream actor in isolation, using compiled first-party crates."""
from pathlib import Path
import json
import subprocess

ticket = Path(__file__).parent
root = next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
generated = ticket/"🗑️generated"
out = generated/"stream-actor"
out.mkdir(exist_ok=True)
source = next(root.glob("*framework/*products/*repo/🔨*/*library/*build/*remote-execution/*offload/*checkout-test/🌊️stream/🦀️.rs"))
cases = json.loads((source.parents[1]/"🧪️tests/🌊️stream/🔣️.json").read_bytes())
import sys
if len(sys.argv) > 1:
    executable = Path(sys.argv[1]).resolve(strict=True)
else:
    main = out/"main.rs"
    main.write_text(f'#[path={json.dumps(str(source),ensure_ascii=False)}] mod stream;\nfn main() {{ std::process::exit(stream::try_run(&std::env::args_os().skip(1).collect::<Vec<_>>()).unwrap_or(1)); }}\n')
    deps = generated/"entry/debug/deps"
    args = ["rustc","--edition=2021",str(main),"-L",f"dependency={deps}"]
    for name in ["serde_json","semio_framework_io_base64"]:
        lib = max((p for p in deps.glob(f"lib{name}-*.rlib") if p.is_file()),key=lambda p:p.stat().st_mtime)
        args += ["--extern",f"{name}={lib}"]
    for name,flags in [("test",["--test"]),("actor",[])]:
        subprocess.run([*args,*flags,"-o",str(out/name)],check=True)
    subprocess.run([str(out/"test")],check=True)
    executable = out/"actor"
actor = [str(executable),"--native-fleet-output-stream"]
def exchange(rows):
    wire = "".join(json.dumps(row,ensure_ascii=False)+"\n" for row in rows)
    run = subprocess.run(actor,input=wire.encode(),capture_output=True,timeout=5)
    return run.returncode,[json.loads(v) for v in run.stdout.splitlines()]
for case in cases["cases"]:
    rows = [{"nonce":cases["nonce"]}]
    rows.extend({"chunk":frame.get("raw",json.dumps(frame,ensure_ascii=False))} for frame in case["frames"])
    code,answers = exchange(rows)
    assert code == 0 and answers[0] == {"ready":True}, (case,answers)
    accepted = [a for a in answers[1:] if a["accepted"]]
    assert "".join(a["text"] for a in accepted) == case["expected"]["streamed"], case
    assert (accepted[-1]["offset"] if accepted else 0) == case["expected"]["bytes"], case
assert exchange([{"nonce":"bad"}]) == (2,[])
assert exchange([{"nonce":cases["nonce"]},{"chunk":"x"*200000}]) == (2,[{"ready":True}])
if len(sys.argv)==1 or "--checkpoint" in sys.argv:
    import base64
    limits=json.loads((source.parents[1]/"🧬️schema/🔣️.json").read_bytes())["policy"]["stream"]
    maximum,chunk=limits["maximumChunks"],limits["maximumChunkBytes"]
    def request(index,data):
        return {"chunk":json.dumps({"version":1,"nonce":cases["nonce"],"index":index,"offset":0,
                "origin":"worker","last":False,"data":base64.b64encode(data).decode()})}
    opened={"nonce":cases["nonce"]}
    code,answers=exchange([opened,*[request(index,b"") for index in range(maximum+1)]])
    assert code==0 and len(answers)==maximum+1 and answers[-1]["ended"] and answers[-1]["index"]==maximum
    assert all(not answer["ended"] for answer in answers[1:-1])
    assert exchange([opened,request(0,b"x"*(chunk+1))])==(0,[{"ready":True},{"accepted":False,"ended":True}])
    print(f"Verified {maximum} ordered acknowledgments and refusal above {chunk} decoded bytes")
from queue import Queue
from threading import Thread
with subprocess.Popen(actor,stdin=subprocess.PIPE,stdout=subprocess.PIPE) as child:
    queue = Queue()
    def read_rows():
        for line in child.stdout: queue.put(json.loads(line))
    thread = Thread(target=read_rows,daemon=True)
    thread.start()
    try:
        def send(value):
            child.stdin.write((json.dumps(value)+"\n").encode())
            child.stdin.flush()
            return queue.get(timeout=5)
        assert send({"nonce":cases["nonce"]}) == {"ready":True}
        piece = {"version":1,"nonce":cases["nonce"],"index":0,"offset":0,"origin":"worker","data":"eA==","last":False}
        expected = {"accepted":True,"ended":False,"index":1,"offset":1,"origin":"worker","text":"x"}
        if len(sys.argv)==1 or "--checkpoint" in sys.argv:
            expected["checkpoint"]={"pending":[],"started":True}
        assert send({"chunk":json.dumps(piece)}) == expected
        child.stdin.close()
        assert child.wait(timeout=5) == 0
    finally:
        if child.poll() is None: child.kill()
    thread.join(timeout=5)
print(f"{len(cases['cases'])} real actor exchanges passed; bounded refusals, live flush and EOF verified against {executable}")
