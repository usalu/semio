"""🐹️ Verify the public Go planner against a physical registered Go workspace."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

root = Path.cwd()
candidate, baseline, generated = map(Path, sys.argv[1:4])
scratch = Path(tempfile.mkdtemp(prefix="gouter-", dir=generated))
sources = scratch / "source"
outer = sources / "outer"
contained = outer / "contained"
module = contained / "pkg"
port = "--plan-owned-test-file-go-v1"
profile = "test-file.native-go.outer-plan.served"
go_marker = "test-file.native-go.served"
environment = {key: value for key, value in os.environ.items()
               if key not in {"SEMIO_TEST_FILE_GO_PLANNER", "SEMIO_TEST_FILE_GO_EXECUTOR", "GOWORK", "SEMIO_REPO_BINARY"}}
environment.update(SEMIO_SOURCE_SNAPSHOT_MODE="off", SEMIO_TEST_FILE_OFFLOAD="never", SEMIO_REPO_PROFILE="1",
                   GOTOOLCHAIN="local")
fixture = root / ("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
                  "🔬️test-file/🏃️run/🐹️go/🧪️tests/outer-plan.json")
data = json.loads(fixture.read_bytes())
for name, text in data["materials"].items():
    path = sources / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
(sources / "go.work").write_text("go 1.21\n\nuse (\n    ./outer\n    ./outer/contained\n)\n")
source = r"""package pkg
import ("fmt"; "os"; "testing"; "time")
func TestWorkspace(t *testing.T) {
    cwd, err := os.Getwd()
    if err != nil { t.Fatal(err) }
    if expected := os.Getenv("SEMIO_TEST_GO_WANT_GOWORK"); os.Getenv("GOWORK") != expected {
        t.Fatalf("GOWORK=%q, expected %q", os.Getenv("GOWORK"), expected)
    }
    if path := os.Getenv("SEMIO_TEST_GO_WITNESS"); path != "" {
        if err := os.WriteFile(path, []byte(fmt.Sprintf("%d\n%s", os.Getpid(), cwd)), 0600); err != nil { t.Fatal(err) }
    }
    if os.Getenv("SEMIO_TEST_GO_WAIT") == "1" { time.Sleep(time.Minute) }
}
"""
file = module / "probe_test.go"
file.write_text(source)
relative = file.relative_to(root).as_posix()
baseline_only = os.environ.get("SEMIO_TEST_GO_OUTER_ONLY_BASELINE") == "1"
candidate_only = os.environ.get("SEMIO_TEST_GO_OUTER_ONLY_CANDIDATE") == "1"
for row in ([] if baseline_only else data["cases"]):
    request = {"version":1,"cwd":str(sources/row["cwd"]),"files":row["files"],"language":"en"}
    if "extra" in row:
        request["extra"] = row["extra"]
    child = subprocess.run([candidate, port, root], cwd=sources,
                           env={**environment,"SEMIO_TEST_FILE_GO_PLANNER":str(candidate)}, input=json.dumps(request),
                           capture_output=True,text=True,timeout=8)
    if row.get("declined"):
        assert child.returncode == 75 and child.stdout == "", (row,child)
    else:
        expected = [[(sources/path).relative_to(root).as_posix(),
                     (sources/directory).relative_to(root).as_posix(),argument] for path,directory,argument in row["routes"]]
        assert child.returncode == 0, (row,child)
        reply=json.loads(child.stdout)
        assert sorted(reply)==["plan","used","version"] and reply["version"]==1
        received = [[route["file"], route["selection"]["directory"],route["selection"]["arguments"][1]]
                    for route in reply["plan"]["files"]]
        assert received == expected, (row,received)
        assert all(route[0] in reply["used"] and route[1]+"/go.mod" in reply["used"] for route in expected)
        assert any(path.endswith("🔬️test-file/🔣️.json") for path in reply["used"])
print(json.dumps({"physicalPlannerCases":len(data["cases"])}), flush=True)
if os.environ.get("SEMIO_TEST_GO_OUTER_PLAN_ONLY") == "1":
    sys.exit(0)

def run(exe,args,label,extras=None,seconds=120):
    started=time.monotonic()
    command=[exe,"--repo",root,*args]
    stdout,stderr=scratch/f"{label}.out",scratch/f"{label}.err"
    with stdout.open("wb") as out,stderr.open("wb") as err:
        child=subprocess.Popen(command,cwd=root,env={**environment,**(extras or {})},stdout=out,stderr=err)
        expired=False
        try:
            child.wait(timeout=seconds)
        except subprocess.TimeoutExpired:
            expired=True
            if os.name=="posix":
                child.send_signal(signal.SIGINT)
            else:
                child.terminate()
            try:
                child.wait(timeout=15)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait(timeout=5)
    print(json.dumps({"case":label,"status":child.returncode,"expired":expired,
                      "milliseconds":(time.monotonic()-started)*1000,"log":str(stderr)}),flush=True)
    assert not expired,(label,stderr.read_text())
    return subprocess.CompletedProcess(command,child.returncode,stdout.read_bytes(),stderr.read_bytes())

def verdict(result):
    value=json.loads(result.stdout)
    return {**value,"seconds":None,"files":[{k:v for k,v in row.items() if k not in
            {"seconds","runningMs","waitedMs","schedulerWaitedMs","tail"}} for row in value["files"]]}

tool = lambda words: ["tools","exec","--cwd",str(contained),"go","--",*words]
verify_managed_oracle=os.environ.get("SEMIO_TEST_GO_OUTER_SKIP_ORACLE")!="1"
if verify_managed_oracle:
    go_list=run(baseline,tool(["list","-json","./pkg"]),"go-list",seconds=45)
    assert go_list.returncode==0,go_list.stderr.decode()
    package=json.loads(go_list.stdout)
    assert Path(package["Dir"])==module and Path(package["Module"]["Dir"])==contained and file.name in package["TestGoFiles"]
for index,(lang,workmode) in enumerate((("en",None),("de","off"))):
    extras={} if workmode is None else {"GOWORK":workmode,"SEMIO_TEST_GO_WANT_GOWORK":workmode}
    if verify_managed_oracle:
        effective=run(baseline,tool(["env","GOWORK"]),f"go-env-{lang}",extras,seconds=45)
        assert effective.returncode==0 and effective.stdout.decode().strip()==(str(sources/"go.work") if workmode is None else "off")
    subjects=[("native",candidate)] if candidate_only else [("baseline",baseline)] if baseline_only else [("baseline",baseline),("native",candidate)]
    seen={}
    for label,exe in (subjects if index%2==0 else subjects[::-1]):
        witness=scratch/f"{label}-{lang}.body"
        outcome=run(exe,[f"--lang={lang}","test-file","--json","--",relative],f"{label}-{lang}",
                    {**extras,"SEMIO_TEST_GO_WITNESS":str(witness)})
        assert outcome.returncode==0, outcome.stderr.decode()
        assert (profile.encode() in outcome.stderr)==(label=="native"), outcome.stderr.decode()
        if label=="native":
            assert go_marker.encode() in outcome.stderr, outcome.stderr.decode()
        assert witness.read_text().splitlines()[1]==str(module)
        seen[label]=verdict(outcome)
    if len(seen)==2:
        assert seen["native"]==seen["baseline"],seen
    assert all(result["status"]=="passed" and result["files"][0]["file"]==relative for result in seen.values()),seen
if baseline_only:
    sys.exit(0)

isolated=os.environ.get("SEMIO_TEST_GO_NO_PEER_STATE")
if isolated is not None:
    state=Path(isolated)
    assert state.is_absolute() and state.is_dir() and len(isolated)<=120
    assert not (state/"f/machine.json").exists(), "isolated verification cannot use an enrolled machine state"
    remote = run(candidate,["--lang=en","test-file","--json","--remote-only","--",relative],"no-peer",
                 {"SEMIO_MACHINE_STATE_DIRECTORY":isolated,"SEMIO_FLEET_FETCH":"off","SEMIO_TEST_FILE_OFFLOAD":"always",
                  "SEMIO_TEST_GO_WITNESS":str(scratch/"forbidden-remote-body")})
    assert remote.returncode==1 and profile.encode() in remote.stderr
    assert "no-idle-machine" in verdict(remote)["files"][0]["error"],remote.stderr.decode()
    assert go_marker.encode() not in remote.stderr and not (scratch/"forbidden-remote-body").exists()

if os.environ.get("SEMIO_TEST_GO_OUTER_CANCEL")=="1" and os.name=="posix":
    witness=scratch/"cancel.body"
    with (scratch/"cancel.out").open("wb") as out,(scratch/"cancel.err").open("wb") as err:
        child=subprocess.Popen([candidate,"--repo",root,"--lang=en","test-file","--json","--",relative],
                               cwd=root,env={**environment,"GOWORK":"off","SEMIO_TEST_GO_WANT_GOWORK":"off",
                                             "SEMIO_TEST_GO_WITNESS":str(witness),"SEMIO_TEST_GO_WAIT":"1"},
                               stdout=out,stderr=err)
        try:
            until=time.monotonic()+120
            while not witness.is_file():
                assert child.poll() is None and time.monotonic()<until
                time.sleep(.05)
            pid=int(witness.read_text().splitlines()[0])
            child.send_signal(signal.SIGINT)
            assert child.wait(timeout=20)==130
            for _ in range(50):
                try:
                    os.kill(pid,0)
                except ProcessLookupError:
                    break
                time.sleep(.1)
            else:
                raise RuntimeError(f"Go child {pid} remained live")
        finally:
            if child.poll() is None:
                child.terminate()
                child.wait(timeout=15)
    assert profile.encode() in (scratch/"cancel.err").read_bytes() and (scratch/"cancel.out").stat().st_size==0
    print(json.dumps({"case":"cancel","status":130,"goChildRetired":True}),flush=True)
