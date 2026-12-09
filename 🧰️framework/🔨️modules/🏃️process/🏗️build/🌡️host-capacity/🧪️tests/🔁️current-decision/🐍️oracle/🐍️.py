"""🔁️ Independent Python oracle of the stance of a waiter towards the decision code on disk: it keeps deciding with the code it loaded while the version on disk is the one it loaded (or cannot be read), and asks a fresh process otherwise. The rule is a table over the two versions. Run `python3 -I 🐍️.py --write` to regenerate the stored vectors that the TypeScript gate and the Rust selection are compared with, `--check` to see whether they are current.
@see ../../../🎫️gate/🔁️current-decision/🟦️.ts
@see ../../../🎫️gate/🚪️selection/current.rs"""
import json,os,sys

HERE=os.path.dirname(os.path.abspath(__file__))
TARGET=os.path.join(HERE,"..","🧫️fixtures","🔣️.json")
VERSIONS=["","a","a1b2c3d4e5f60718","a1b2c3d4e5f60719","ffffffffffffffff"]

def stance(loaded,current):
    if current is None:return "keep"
    return "keep" if current==loaded else "fresh"

def build():
    rows=[]
    for loaded in VERSIONS:
        for current in [None]+VERSIONS:
            rows.append({"loaded":loaded,"current":current,"expect":stance(loaded,current)})
    return {"stances":rows}

def main():
    mode=sys.argv[1] if len(sys.argv)>1 else "--check"
    document=build()
    if mode=="--write":
        with open(TARGET,"w",encoding="utf8") as handle:json.dump(document,handle,ensure_ascii=False,indent=1);handle.write("\n")
    elif mode=="--check":
        if json.load(open(TARGET,encoding="utf8"))!=document:sys.exit("stale vectors: run --write")
        print("vectors equal the oracle")
    else:sys.exit("usage: --write|--check")

if __name__=="__main__":main()
