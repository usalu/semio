"""🔁️ Independent Python oracle of the stance of a waiter towards the decision code on disk: it keeps deciding with the code it loaded while the version on disk is the one it loaded (or cannot be read), and asks a fresh process otherwise. The rule is a table over the two versions. Run `python3 -I 🐍️.py --write` to regenerate the stored vectors that the TypeScript gate and the Rust selection are compared with, `--check` to see whether they are current.
@see ../../../🎫️gate/🔁️current-decision/🟦️.ts
@see ../../../🎫️gate/🚪️selection/current.rs"""
import importlib.util
from pathlib import Path
import json,os,sys

HERE=os.path.dirname(os.path.abspath(__file__))
TARGET=os.path.join(HERE,"..","🧫️fixtures","🔣️.json")
FIXTURE_UPDATE_HELPER = next(parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py").is_file())
FIXTURE_UPDATE_SPEC = importlib.util.spec_from_file_location("fixture_update", FIXTURE_UPDATE_HELPER)
fixture_update = importlib.util.module_from_spec(FIXTURE_UPDATE_SPEC)
FIXTURE_UPDATE_SPEC.loader.exec_module(fixture_update)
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
    print(fixture_update.expect_fixture(TARGET,json.dumps(build(),ensure_ascii=False,indent=1)+"\n"))

if __name__=="__main__":main()
