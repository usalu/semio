"""H155: declares (add) or removes (remove) the peak of the typecheck proof test file in the test file budgets table (the table is sorted by path: a ticket path sorts first), exactly reversible. usage: budget-window.py add|remove <proof-test-path>"""
import sys
P="🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json"
mode,path=sys.argv[1],sys.argv[2]
text=open(P,encoding="utf8").read()
head='  "files": [\n'
entry='    {\n      "path": "%s",\n      "megabytes": 8000,\n      "reason": "H155 proof window: the real land typecheck in one test process (removed after the proof)"\n    },\n'%path
if mode=="add":
    assert entry not in text and head in text
    text=text.replace(head,head+entry,1)
else:
    assert entry in text
    text=text.replace(entry,"",1)
open(P,"w",encoding="utf8").write(text)
