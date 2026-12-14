import json,ifcopenshell
from pathlib import Path
t=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/")
c=json.loads((t/"ground-bay-history.vectors.json").read_text())["captures"][0]
f=ifcopenshell.open(str(t/c["path"]))
for i in [706,722,732,742,752,776,792,802,816,826]:
 print(i,f[i].Tag)
