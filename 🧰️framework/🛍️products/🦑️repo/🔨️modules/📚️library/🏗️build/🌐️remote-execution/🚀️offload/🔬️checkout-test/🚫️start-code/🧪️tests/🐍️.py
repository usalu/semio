"""🚫️ Independent Python oracle of `🔣️.json`: which changesets stay on this machine. Usage: python3 -I 🐍️.py"""
import json,os
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"🔣️.json"),encoding="utf8"));L=json.load(open(os.path.join(HERE,"..","🔣️.json"),encoding="utf8"))
def start(path): return path.startswith(tuple(L["folders"])) and not set(L["excluded"])&set(path.split("/"))
print(json.dumps([any(map(start,row["paths"])) for row in F["changesets"]]))
