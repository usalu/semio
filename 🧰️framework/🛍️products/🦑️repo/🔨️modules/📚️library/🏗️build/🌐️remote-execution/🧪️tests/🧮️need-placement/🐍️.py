"""🪅️ Independent Python oracle of the batch placement of gate files: one land batch sends several test files at once; each file declares its own need (its row of the file budget table, the class megabytes for a file nobody measured), the scheduler charges a placed file a share of that need until its first heartbeat and spreads the files over every ready machine with room above its floor, one file per machine and round. Compares the old flat charge (every file the class megabytes, charged whole) with the per-file need over the machines of the 11/29 16:38 batch (the real rows of the 16 GB Macs: 1.0 to 4.3 GB above the floor). Reads the numbers from the schema. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale."""
import json,os,sys
import importlib.util,pathlib

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE=os.path.dirname(os.path.abspath(__file__))
SCHEMA=os.path.join(HERE,"..","..","🌡️load","🧮️need","🧬️schema","🔣️.json")
RULES=json.load(open(SCHEMA))["definitions"]["Policy"]["const"]
TARGET=os.path.join(HERE,"🔣️.json")
FLOOR=2048
CORES=8
CONCURRENCY=2
CLASS=RULES["classes"]["test-file"]["megabytes"]
STARTING=RULES["charge"]["startingBasisPoints"]

def need_of(declared):
    bounds=RULES["declared"]
    if isinstance(declared,int) and not isinstance(declared,bool) and bounds["minimumMegabytes"]<=declared<=bounds["maximumMegabytes"]:return declared
    return CLASS

def plan(workers,files,flat):
    committed={name:0 for name,_ in workers};running={name:0 for name,_ in workers};available=dict(workers)
    queue=[(index,file) for index,file in enumerate(files)];placed=[]
    while queue:
        free=[name for name,_ in workers];round_=[]
        for index,file in queue:
            need=CLASS if flat else need_of(file["declared"]);best=None;best_score=None
            for name in free:
                if running[name]>=CONCURRENCY:continue
                if available[name]-FLOOR-committed[name]<need:continue
                score=running[name]/CORES
                if best is None or score<best_score or (score==best_score and (running[name]<running[best] or (running[name]==running[best] and name<best))):best=name;best_score=score
            if best is None:continue
            round_.append((index,file,best,need));free.remove(best)
        if not round_:break
        for index,file,name,need in round_:
            running[name]+=1;committed[name]+=need if flat else -(-need*STARTING//10000)
            placed.append({"file":file["path"],"worker":name,"need":need})
        queue=[(index,file) for index,file in queue if index not in {row[0] for row in round_}]
    return {"placed":placed,"waiting":[file["path"] for _,file in queue]}

MACHINES=[("g1-m03",5777),("g1-m10",5381),("g1-m12",4204),("g1-m14",5548),("g1-m15",5578),("g1-m11",4578),("g1-m07",4627),("g1-m16",4585)]
BATCHES=[
 ("six files of one land batch, median budgets",[("a/one.ts",1400),("a/two.ts",900),("a/three.ts",1400),("a/four.ts",1500),("a/five.ts",3187),("a/six.ts",1300)]),
 ("six files, none measured",[(f"b/file{n}.ts",None) for n in range(6)]),
 ("twelve files overflow the room",[(f"c/file{n}.ts",1400+100*(n%4)) for n in range(12)]),
 ("a file above the bounds counts as its class",[("d/huge.ts",9000),("d/tiny.ts",100),("d/ok.ts",1400)]),
]
SCENES=[
 ("g1-m03..m16 11/29 16:38, room 1.0 to 3.7 GB",MACHINES),
 ("two machines only, room 1.4 and 1.9 GB",[("g1-m12",3500),("g1-m11",3990)]),
]

def build():
    cases=[]
    for scene,workers in SCENES:
        for name,rows in BATCHES:
            files=[{"path":path,"declared":declared} for path,declared in rows]
            cases.append({"name":f"{scene} / {name}","workers":[{"name":n,"available":a} for n,a in workers],"files":files,"perFile":plan(workers,files,False),"flat":plan(workers,files,True)})
    return {"rules":RULES,"floorMegabytes":FLOOR,"cores":CORES,"concurrency":CONCURRENCY,"cases":cases}

if __name__=="__main__":
    text=json.dumps(build(),indent=1,ensure_ascii=False)+"\n"
    try:
        fixtures.expect_fixture(TARGET, text)
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
