"""Runs the three Python oracles of the Cargo probe stage over their vectors and compares them with what the vectors expect: `python3 -I cargo-probe-oracle-check.py <check-stage>`. Small and fast; no build, no bun."""
import json,subprocess,sys,os
tree=os.path.join(sys.argv[1],"tree")
build="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
ready=build+"🌐️remote-execution/🛰️sidecar/🚦️ready/"
def path(name):
    staged=os.path.join(tree,name)
    return staged if os.path.isfile(staged) else os.path.join("/Users/ueli/Documents/semio",name)
def load(name): return json.load(open(path(name),encoding="utf-8"))
def run(args,stdin=None):
    out=subprocess.run([sys.executable,"-I",*args],capture_output=True,text=True,input=stdin)
    if out.returncode: sys.exit(out.stderr)
    return json.loads(out.stdout)
failures=[];count=0
def same(name,got,want):
    global count;count+=1
    if got!=want: failures.append((name,got,want))
degraded=ready+"🩹️degraded/";probe=degraded+"🔬️probe/🦀️cargo/"
got=run([path(probe+"🐍️.py"),path(probe+"🧬️schema/🔣️.json"),path(probe+"🧪️vectors.json"),path(ready+"🥵️host-starved/🧬️schema/🔣️.json")])
vectors=load(probe+"🧪️vectors.json")
for sequence,rows in zip(vectors["sequences"],got["sequences"]):
    for index,(step,row) in enumerate(zip(sequence["steps"],rows)):
        record=row["record"]
        same(f'{sequence["name"]} #{index}',{"due":row["due"],"code":record["code"],"outcome":record["outcome"],"offered":row["offered"],"nextInMs":row["nextInMs"],"starved":(record["starved"] or {}).get("count",0),"failures":row["failures"],"unproven":(record["unproven"] or {}).get("count",0)},step["expected"])
for case,answer in zip(vectors["classify"],got["classify"]): same(case["name"],answer,case["expected"])
got=run([path(degraded+"🐍️.py"),path(ready+"🧬️schema/🔣️.json"),path(degraded+"🧪️vectors.json"),path(probe+"🧬️schema/🔣️.json")])
vectors=load(degraded+"🧪️vectors.json")
for case,row in zip(vectors["publication"],got["publication"]):
    record=row["degraded"]
    flat={"ready":row["ready"],"degraded":None if record is None else {k:v for k,v in record.items() if k not in("en","de")},"next":row["next"]}
    same(case["name"],flat,case["expected"])
for case,row in zip(vectors["cargo"],got["cargo"]): same(case["name"],[row["degraded"]["capabilitiesWithheld"],row["questioned"]],[case["capabilitiesWithheld"],case["questioned"]])
eligibility=build+"🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🪪️eligibility/"
why=load(eligibility+"🧪️why.json")
got=run([path(eligibility+"🐍️why.py"),path(eligibility+"🔣️.json")],json.dumps([case["rows"] for case in why]))
for case,row in zip(why,got): same(case["id"],row,{"en":case["en"],"de":case["de"]})
import importlib.util
spec=importlib.util.spec_from_file_location("once",os.path.join(os.path.dirname(os.path.abspath(__file__)),"cargo-probe-once.py"));once=importlib.util.module_from_spec(spec);spec.loader.exec_module(once)
policy=load(probe+"🧬️schema/🔣️.json")["definitions"]["Policy"]["const"];starved=load(ready+"🥵️host-starved/🧬️schema/🔣️.json")["definitions"]["Policy"]["const"]
same("cargo-probe-once.py patterns",[once.MEMORY,once.LINKER,once.PROOF,once.MEMORY_EXIT,once.PACKAGE,once.BINARY,once.CFG],[policy["memoryPatterns"]+starved["unfundablePatterns"]+starved["preemptionPatterns"],policy["linkerPatterns"],policy["proofPatterns"],policy["memoryExit"],policy["target"]["package"],policy["target"]["binary"],policy["target"]["cfg"]])
for case in load(probe+"🧪️vectors.json")["classify"]:
    run_=case["run"]
    if run_["stopped"] is None: same("once: "+case["name"],once.classify(case["check"],run_["exit"],run_["signal"],run_["lines"]),case["expected"])
for name,value,want in failures: print("DIFFERS",name,"\n  oracle:",json.dumps(value,ensure_ascii=False),"\n  vector:",json.dumps(want,ensure_ascii=False))
print(count,"cases,",len(failures),"differ")
sys.exit(1 if failures else 0)
