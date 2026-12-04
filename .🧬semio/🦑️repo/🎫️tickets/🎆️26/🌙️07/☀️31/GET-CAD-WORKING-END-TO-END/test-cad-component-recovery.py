"""🧪 Compare deferred admission with neutral vectors and SQLite's independent predicate."""
import importlib.util
import json
import os
from pathlib import Path
import sqlite3
import sys

HERE=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("recovery",HERE/"watch-cad-component-recovery.py")
module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
if "--inject-producer-fault" in sys.argv:module.busy=lambda _:False
db=sqlite3.connect(":memory:")
vectors=json.loads((HERE/"cad-component-recovery-vectors.json").read_text())
for v in vectors:
    rows={20:{"started":"warden","command":"warden"}}
    if v["priority"]!="gone":rows[10]={"started":"old" if v["priority"]=="same" else "new","command":"priority"}
    if v["producer"]:rows[30]={"started":"producer","command":"repo cargo build -p semio-hub-cad-component --target wasm32-wasip2"}
    state={"pid":20,"atMs":100000,"mode":"enforce","hold":False}
    if v["warden"]=="stale":state["atMs"]=85000
    if v["warden"]=="future":state["atMs"]=100001
    if v["warden"]=="hold":state["hold"]=True
    if v["warden"]=="observe":state["mode"]="observe"
    if v["warden"]=="dead":del rows[20]
    actual=module.admission({"priority":(10,"old")},rows,state,100000,v["available"],v["required"])
    oracle=bool(db.execute("select ? != 'same' and not ? and ? = 'clear' and ?>=?",(v["priority"],v["producer"],v["warden"],v["available"],v["required"])).fetchone()[0])
    assert actual==oracle==v["expected"],v["name"]
for row in json.loads((HERE/"cad-component-source-cut-vectors.json").read_text()):
    observed=[]
    expected={"source":row["ready"]}
    changed={"source":row["after"]}
    def sources():
        observed.append("sources")
        return expected if len(observed)==1 else changed
    def owned(command, log, timeout):
        observed.append("preflight")
        assert command==["repo","preflight"] and timeout==600
        return row["status"]
    original_sources,original_owned=module.sources,module.owned
    module.sources,module.owned=sources,owned
    try:
        try:
            actual=module.preflight_sources(None,600)
        except (RuntimeError,ValueError):
            actual=None
        oracle=bool(db.execute("select ?=0 and ?=?", (row["status"],row["ready"],row["after"])).fetchone()[0])
        assert (actual==expected)==oracle==row["accepted"],row["name"]
        assert observed==(["sources","preflight","sources"] if row["status"]==0 else ["sources","preflight"]),row["name"]
    finally:
        module.sources,module.owned=original_sources,original_owned

for row in json.loads((HERE/"cad-component-dispatch-retry-vectors.json").read_text()):
    signals, cuts, observed = map(iter, (row["ready"], row["cuts"], row["observed"]))
    preflights, sleeps = [], []
    def preflight(log, timeout):
        assert 899 <= timeout <= 900
        cut = next(cuts)
        preflights.append(cut)
        return {"source": cut}
    previous = module.preflight_sources, module.sources, module.time.sleep
    module.preflight_sources = preflight
    module.sources = lambda: {"source": next(observed)}
    module.time.sleep = sleeps.append
    try:
        result = module.dispatch_sources(None, lambda: next(signals), module.time.monotonic() + 900)
        oracle = db.execute("select value from json_each(?) order by key desc limit 1", (json.dumps(row["observed"]),)).fetchone()[0]
        assert result == {"source": oracle} == {"source": row["result"]}, row["name"]
        assert len(preflights) == row["preflights"] and len(sleeps) == row["sleeps"], row["name"]
    finally:
        module.preflight_sources, module.sources, module.time.sleep = previous

assert module.busy("repo tools exec python -- run-cad-fresh-component.py --label test")
assert module.busy("cargo build -p semio-hub-cad-component --target wasm32-wasip2")
assert module.busy("rustc --crate-name semio_hub_cad_component")
assert not module.busy("python watch-cad-component-recovery.py --priority hub=1")
assert not module.busy("cargo build -p semio-hub-stdio-cad")
with open(os.devnull,"w") as sink:
    status=module.owned(["repo","tools","exec","--light","python","--","-c","import time; time.sleep(60)"],sink,1)
assert status==124
print(f"{len(vectors)} independent admission vectors and producer census passed")
