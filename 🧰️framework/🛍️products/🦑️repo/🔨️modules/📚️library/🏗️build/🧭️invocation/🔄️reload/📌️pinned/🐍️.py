"""📌️ Independent model of the renewal of a pinned service: reads the vectors given as argument and prints the verdict of every case as JSON.
@see ./🧪️vectors.json
"""
import json,sys

def verdict(case):
    new,old=case["next"],case["running"]
    if new is None:return "incomplete"
    code_differs=old["revision"] is None or new["revision"]!=old["revision"]
    if new["snapshot"]==old["snapshot"] or not (code_differs or case["failing"]):return "same"
    if not case["idle"]:return "waiting"
    return ("crowded","renew")[case["room"]]

print(json.dumps([verdict(row["facts"]) for row in json.load(open(sys.argv[1],encoding="utf-8"))]))
