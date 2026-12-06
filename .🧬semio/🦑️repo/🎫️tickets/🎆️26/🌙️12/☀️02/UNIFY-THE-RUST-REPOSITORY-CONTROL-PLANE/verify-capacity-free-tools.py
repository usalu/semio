"""🧪 Compare capacity-free public execution to the retained route and an independent subprocess."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import statistics
import subprocess
import sys
import tempfile
import time

root, reference, candidate, scratch = map(Path, sys.argv[1:])
fixture = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🧪️tests/tools-exec-routing.json"
registry = json.loads((root / "🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json").read_bytes())
routes = json.loads(fixture.read_bytes())
lookup = {name: entry for entry in registry["tools"] for name in [entry["id"], *entry["commands"]]}
for row in routes:
    argv = row["args"]
    boundary = argv.index("--") if "--" in argv else len(argv)
    head, tail = argv[:boundary], argv[boundary+1:]
    operands = []
    skip = False
    for word in head[head.index("exec")+1:]:
        if skip:
            skip = False
        elif word == "--cwd":
            skip = True
        elif not word.startswith("-"):
            operands.append(word)
    tool = operands[0].removesuffix(".exe") if operands else ""
    entry = lookup.get(tool)
    if entry and tool=="rustup" and "run" in tail:
        command = [word for word in tail[tail.index("run")+1:] if word not in {"--install","--"}]
        entry = lookup.get(command[1],entry) if len(command)>1 else entry
    light = "--light" in head
    owns_managed_windows = row["platform"]=="win32" and tool in {"cc","gcc","clang","rustc"}
    special = (tool=="rustup" and not light) or any(flag.startswith(("--capture","--expect-tool-probe")) for flag in head)
    routed = bool(entry and not special and not owns_managed_windows and entry["capacity"]["mode"] in ({"none","inherit"} if light else {"none"}))
    assert routed==row["native"], row["id"]
print(f"Independent tool registry model: {len(routes)} rows",flush=True)

env = {key: value for key,value in os.environ.items() if not key.startswith("SEMIO_") and key!="REPO_ROOT"}
env.update(SEMIO_RUNTIME_CACHE=str(Path.home()/"Library/Caches/semio/runtimes"),SEMIO_BUILD_SERVICE="off",
           SEMIO_OFFLOAD="never",SEMIO_REPO_PROFILE="1",SEMIO_REPO_CHANGES="off",
           VSCODE_INJECTION="must be dropped",EXTRANEOUS_TEST_VALUE="must be dropped")
mark = "tools.exec.capacity-free"
tar = shutil.which("tar")
assert tar
env["SEMIO_TOOL_TAR"] = tar

def execute(binary, arguments, language, machine_env, data=b""):
    """⏱️ Read both streams, status and elapsed time from the public command."""
    before = time.monotonic_ns()
    run = subprocess.run([binary,"--repo",root,f"--lang={language}","tools","exec",*arguments],
                         cwd=root,env=machine_env,input=data,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=30)
    text = run.stderr.decode("utf8")
    semantic = "".join(line for line in text.splitlines(keepends=True)
                       if not line.startswith(("#repo-profile","#seq","#total")) and not (line[:1].isdigit() and "\t" in line))
    return run.returncode,run.stdout,semantic,text,(time.monotonic_ns()-before)/1e6

times = {"retained":[],"native":[]}
direct = subprocess.run([tar,"--version"],capture_output=True,check=True)
for sample in range(7):
    pair = [("retained",reference),("native",candidate)]
    for label,binary in pair if sample%2==0 else reversed(pair):
        code,out,_,profile,elapsed = execute(binary,["tar","--","--version"],"de" if sample%2 else "en",env)
        assert (code,out)==(0,direct.stdout), (label,code,out,profile)
        assert (mark in profile)==(label=="native"), (label,profile)
        times[label].append(elapsed)
print(json.dumps({"systemTar":str(tar),"elapsedMedianMs":{label:statistics.median(value) for label,value in times.items()},
                  "samples":times}),flush=True)

if os.name=="posix":
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="te-",dir=scratch) as name:
        work=Path(name)
        tool=work/"tar"
        tool.write_text(f"#!{sys.executable}\n"+"""import json,os,signal,sys,time
if sys.argv[1:]==["sleep"]:
    with open("birth","w") as marker:
        marker.write(str(os.getpid()))
    while True: time.sleep(1)
print(json.dumps({"cwd":os.getcwd(),"arguments":sys.argv[1:],"data":sys.stdin.buffer.read().hex(),
        "language":os.getenv("SEMIO_LANGUAGE"),"tool":os.getenv("SEMIO_TOOL_RUN"),
        "filtered":"VSCODE_INJECTION" not in os.environ and "EXTRANEOUS_TEST_VALUE" not in os.environ}))
print("fixture stderr",file=sys.stderr)
sys.exit(19)
""")
        tool.chmod(0o700)
        selected=dict(env,SEMIO_TOOL_TAR=str(tool))
        tail=["two words","","--lang=de","Grüße 🦑","--","--help"]
        payload=bytes(range(256))*39
        for language in ("en","de"):
            expected={"cwd":str(work.resolve()),"arguments":tail,"data":payload.hex(),"language":language,"tool":"tar","filtered":True}
            for label,binary in [("retained",reference),("native",candidate)]:
                code,out,err,profile,_=execute(binary,["--cwd",str(work),"tar","--",*tail],language,selected,payload)
                assert code==19 and json.loads(out)==expected and "fixture stderr" in err,(label,code,out,err,profile)
                assert (mark in profile)==(label=="native"),(label,profile)
        print("EN and DE argv, cwd, stdin, both streams, filtering and status 19 agree",flush=True)

        tree=work/"birth"
        process=subprocess.Popen([candidate,"--repo",root,"--lang=en","tools","exec","--cwd",work,"tar","--","sleep"],
                                 cwd=root,env=selected,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
        try:
            until=time.monotonic()+10
            while not tree.is_file() and time.monotonic()<until and process.poll() is None:
                time.sleep(.025)
            assert tree.is_file()
            child=int(tree.read_text())
            process.send_signal(signal.SIGINT)
            _,notes=process.communicate(timeout=10)
            assert process.returncode==130 and mark.encode() in notes,notes
            try:
                os.kill(child,0)
            except ProcessLookupError:
                pass
            else:
                raise RuntimeError("Owned child still exists")
            print("SIGINT exit 130 and exact child reaped",flush=True)
        finally:
            if process.poll() is None:
                process.kill()
                process.wait(timeout=5)

print(json.dumps({"candidateSha256":hashlib.sha256(candidate.read_bytes()).hexdigest()}))
