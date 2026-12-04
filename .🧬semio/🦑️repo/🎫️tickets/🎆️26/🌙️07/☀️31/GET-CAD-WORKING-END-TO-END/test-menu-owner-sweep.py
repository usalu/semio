"""🧪️ Drive every deferred menu phase through controlled fake process ports."""
import argparse
import json
import os
from pathlib import Path
import runpy
import sqlite3
import subprocess
import sys
import tempfile
import time
from types import SimpleNamespace

HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE))
script=runpy.run_path(str(HERE/"watch-menu-owner-sweep.py"))
main=script["main"]
g=main.__globals__
vectors=json.loads((HERE/"menu-recovery-vectors.json").read_text())
for v in vectors:
    receipts={name:{"name":"generate-"+name,"status":"failed","exitCode":v[key],"command":["repo","run",target,"--configuration=prototype"]} for name,target,key in (("puzzle-3d","@semio-tech/puzzle-3d-rs:graph-generate","puzzleExit"),("jack","@semio-tech/trinity-jack-rs:graph-generate","jackExit"))}
    summary={"version":1,"results":[*receipts.values(),{"name":"check-puzzle","status":v["checkPuzzle"],"reason":"generator-failed"},{"name":"check-jack","status":v["checkJack"],"reason":"generator-failed"},{"name":"runtime-puzzle","status":v["runtimePuzzle"],"reason":"check-not-passed"}]}
    with sqlite3.connect(":memory:") as db:oracle=bool(db.execute("select ?=124 and ?=1 and ?='skipped' and ?='skipped' and ?='skipped'",(v["puzzleExit"],v["jackExit"],v["checkPuzzle"],v["checkJack"],v["runtimePuzzle"])).fetchone()[0])
    try:selected=script["recovery_phases"](receipts,summary)
    except ValueError:actual=False
    else:actual=selected=={"puzzle","jack"}
    assert actual==oracle==v["expected"],v["name"]
with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as scratch:
    root=Path(scratch);ticket=root/"ticket";ticket.mkdir();base=root/"generated";base.mkdir();warden=root/"warden";warden.mkdir()
    (warden/"state.json").write_text(json.dumps({"mode":"enforce","hold":False,"atMs":time.time()*1000,"pid":os.getpid()}))
    scopes=[]
    for i in range(10):
        manifest=Path("m%d.toml"%i);(root/manifest).write_text('[package]\nname="package-%d"\n'%i)
        scopes.append({"name":"scope-%d"%i,"manifest":str(manifest),"package":"package-%d"%i,"runtimeContextMenu":i<8})
    (ticket/"menu-sweep-scopes.json").write_text(json.dumps({"scopes":scopes}))
    generators=[("puzzle-3d","test:puzzle",Path("gen-puzzle")),("jack","test:jack",Path("gen-jack"))]
    for _,_,path in generators:(root/path).write_text("mock generator output")
    calls=[]
    class Child:
        def __init__(self,cmd,**kwargs):
            calls.append(cmd);kwargs["stdout"].write("Source snapshot sha256:aaaaaaaaaaaa\ntest context_menu_fixture ... ok\n");kwargs["stdout"].flush()
        def wait(self,timeout=None):return 0
    g.update({"ROOT":root,"TICKET":ticket,"BASE":base,"GENERATORS":generators,"HELPER":{"witness":lambda snapshot,expected:{"snapshot":snapshot}},"parse_watch_args":lambda:argparse.Namespace(label="test-label",wait_pid=[2147483646]),"alive":lambda pid:pid==os.getpid(),"subprocess":SimpleNamespace(run=lambda *a,**k:SimpleNamespace(stdout=str(warden)),Popen=Child,STDOUT=subprocess.STDOUT,SubprocessError=subprocess.SubprocessError,TimeoutExpired=subprocess.TimeoutExpired)})
    assert main()==0
    sweep=base/"menu-owner-deferred-sweep-test-label";summary=json.loads((sweep/"summary.json").read_text());rows=summary["results"]
    with sqlite3.connect(":memory:") as db:
        expected=db.execute("select 2+10+8").fetchone()[0]
    assert len(rows)==expected==len(calls)
    assert all(row["status"]=="passed" for row in rows)
    assert len(list(sweep.glob("*.receipt.json")))==expected
    assert (base/"menu-owner-deferred-watch-test-label.log").is_file()
    try:main()
    except FileExistsError:pass
    else:raise AssertionError("duplicate label overwrote evidence")
    scopes[0]["name"]="puzzle";scopes[1]["name"]="jack";scopes[1]["runtimeContextMenu"]=False
    (ticket/"menu-sweep-scopes.json").write_text(json.dumps({"scopes":scopes}))
    prior=base/"menu-owner-deferred-sweep-fresh-wasm-priority";prior.mkdir()
    receipts={name:{"name":"generate-"+name,"status":"failed","exitCode":code,"command":["repo","run",target,"--configuration=prototype"]} for (name,target,_),code in zip(generators,(124,1))}
    watch='Owner PID 321; awaiting {}\n'+''.join('Starting generate-'+name+': '+json.dumps(row["command"])+'\ngenerate-'+name+' failed exit='+str(row["exitCode"])+' matched=0\n' for name,row in receipts.items())
    (base/"menu-owner-deferred-watch-fresh-wasm-priority.log").write_text(watch)
    prior_summary={"version":1,"results":[*receipts.values(),{"name":"check-puzzle","status":"skipped","reason":"generator-failed"},{"name":"check-jack","status":"skipped","reason":"generator-failed"},{"name":"runtime-puzzle","status":"skipped","reason":"check-not-passed"}]}
    (prior/"summary.json").write_text(json.dumps(prior_summary))
    births=iter([{321:{"started":"birth","command":"python watch-menu-owner-sweep.py --label fresh-wasm-priority"}},None,{}])
    pauses=[]
    def census():
        rows=next(births)
        if rows is None:
            assert not calls
            raise subprocess.CalledProcessError(1,["repo","tools","exec"])
        return rows
    g.update({"prior_evidence":lambda:(receipts,{"proof":"hash"}),"census":census,"time":SimpleNamespace(time=time.time,monotonic=time.monotonic,sleep=pauses.append)})
    calls.clear();saved=sys.argv;sys.argv=["watcher","--recover-from","fresh-wasm-priority","--prior-pid","321","--wait-pid","2147483646","--label","recovery-test"]
    try:assert main()==0
    finally:sys.argv=saved
    recovered=json.loads((base/"menu-owner-deferred-sweep-recovery-test/summary.json").read_text())["results"]
    assert [row["name"] for row in recovered]==["generate-puzzle-3d","generate-jack","check-puzzle","check-jack","runtime-puzzle"]
    assert len(calls)==5 and all(row["status"]=="passed" for row in recovered)
    assert pauses==[10]
    assert not (base/"menu-owner-fresh-wasm-priority-recovery.claim").exists()
    for owner,expected_names in (
        ("puzzle",["generate-puzzle-3d","check-puzzle","runtime-puzzle"]),
        ("jack",["generate-jack","check-jack"]),
    ):
        label="prove-"+owner
        calls.clear();sys.argv=["watcher","--prove-owner",owner,"--wait-pid","2147483646","--label",label]
        try:assert main()==0
        finally:sys.argv=saved
        proof=json.loads((base/("menu-owner-deferred-sweep-"+label)/"summary.json").read_text())["results"]
        assert [row["name"] for row in proof]==expected_names
        assert len(calls)==len(expected_names) and all(row["status"]=="passed" for row in proof)
        assert proof[0]["output"]["path"]==("gen-puzzle" if owner=="puzzle" else "gen-jack")
    scopes[2]["name"]="dag"
    (ticket/"menu-sweep-scopes.json").write_text(json.dumps({"scopes":scopes}))
    source=root/script.get("TAGGED_SOURCE",Path("tagged-source.rs"))
    source.parent.mkdir(parents=True,exist_ok=True)
    source.write_text("tagged_pack_source")
    witnesses=[]
    g["HELPER"]={"witness":lambda snapshot,expected:witnesses.append(expected) or {"snapshot":snapshot}}
    calls.clear();sys.argv=["watcher","--check-only","dag","--wait-pid","2147483646","--label","dag-test"]
    try:assert main()==0
    finally:sys.argv=saved
    dag=json.loads((base/"menu-owner-deferred-sweep-dag-test/summary.json").read_text())["results"]
    assert [row["name"] for row in dag]==["check-dag"]
    assert calls==[["repo","cargo","--store=shared","--configuration=prototype","--parallelism=1","--","check","--manifest-path",str(root/"m2.toml"),"--tests","-p","package-2"]]
    with sqlite3.connect(":memory:") as db:
        expected=db.execute("select 1+1").fetchone()[0]
    assert len(witnesses)==1 and len(witnesses[0])==expected
    assert source.relative_to(root) in witnesses[0]
    scopes[3]["name"]="procedural2d";scopes[4]["name"]="flow"
    (ticket/"menu-sweep-scopes.json").write_text(json.dumps({"scopes":scopes}))
    authority=Path("issued-caller.ts")
    g["ISSUED_CALLER_SOURCE"]=authority
    (root/authority).write_text("current issued caller authority")
    for owner,sources in (("procedural2d",{Path("m3.toml"),authority}),("flow",{Path("m4.toml")})):
        calls.clear();witnesses.clear()
        sys.argv=["watcher","--prove-owner",owner,"--wait-pid","2147483646","--label",owner+"-test"]
        try:assert main()==0
        finally:sys.argv=saved
        proof=json.loads((base/f"menu-owner-deferred-sweep-{owner}-test/summary.json").read_text())["results"]
        with sqlite3.connect(":memory:") as db:
            expected=db.execute("select 'check-'||?1 union all select 'runtime-'||?1",(owner,)).fetchall()
        assert [(row["name"],) for row in proof]==expected
        assert [command[6] for command in calls]==["check","test"]
        assert all(row["status"]=="passed" for row in proof)
        assert [set(witness) for witness in witnesses]==[sources]*2
print("20 full sweep phases, six SQLite recovery vectors, five focused phases, the DAG check, and the procedural 2D, Flow, Puzzle and Jack proofs passed")
