"""🗃️ Independent Python oracle of `🔣️.json`: a start publishes unless it was told that this very root takes the stored tools. Usage: python3 -I 🐍️.py"""
import json,os
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
print(json.dumps([0 if row["names"]=="root" else 1 for row in F["starts"]]))
