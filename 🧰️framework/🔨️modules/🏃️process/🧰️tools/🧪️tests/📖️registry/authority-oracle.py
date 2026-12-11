"""📖 Check the execution-policy fixture independently with Python JSON and SQLite."""
import copy
import json
from pathlib import Path
import sqlite3

directory = Path(__file__).resolve().parent
source = (directory.parents[1] / "🔣️.json").read_text()
original = json.loads(source)

def unique(pairs):
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError("duplicate object member")
    return result

def candidate(case):
    if case["id"] == "authored":
        return source
    if case.get("edit") == "duplicate":
        return source.replace(case["needle"],case["replacement"],1)
    doc = copy.deepcopy(original)
    if "pointer" in case:
        item = next(tool for tool in doc["tools"] if tool["id"] == case["tool"]) if "tool" in case else doc
        keys = case["pointer"][1:].split("/")
        for key in keys[:-1]:
            item = item[int(key) if isinstance(item,list) else key]
        final = int(keys[-1]) if isinstance(item,list) else keys[-1]
        if case.get("edit") == "reverse":
            item[final].reverse()
        else:
            item[final] = case["value"]
    return json.dumps(doc,ensure_ascii=False)

def authority(db,wire):
    try:
        doc = json.loads(wire,object_pairs_hook=unique)
    except ValueError:
        return None
    descriptions = [doc["messages"].pop("execUsage"), *(tool.pop("summary") for tool in doc["tools"])]
    for description in descriptions:
        if set(description) != {"en","de"} or not all(isinstance(text,str) and text for text in description.values()):
            return None
    for tool in doc["tools"]:
        tool["capacity"].pop("rules",None)
    return db.execute("select fullkey,type,atom from json_tree(?) order by fullkey",
                      (json.dumps(doc),)).fetchall()

with sqlite3.connect(":memory:") as db:
    expected = authority(db,source)
    assert expected
    cases = json.loads((directory / "authority.json").read_text())
    for case in cases:
        assert (authority(db,candidate(case)) == expected) == case["allow"], case["id"]
    print(f"{len(cases)} execution policy cases agree with SQLite")
