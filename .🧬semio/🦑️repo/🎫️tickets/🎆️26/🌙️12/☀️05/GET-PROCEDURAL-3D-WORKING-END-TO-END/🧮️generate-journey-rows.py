import json,sys
R="/Users/ueli/Documents/semio/"
J=R+"✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/"
M=J+"🧮️matrix/🔣️.json"
m=json.load(open(M,encoding="utf8"))
keep=[r for r in m["rows"] if r["id"] in("examples","inspection")]
tab=lambda k:{"role":"tab","id":"framework.panel."+k,"name":"ui:ui.panel."+k}
combo={"role":"combobox","id":"playground.navbar.fixture"}
opt=lambda e:{"role":"option","name":"g3d-examples:examples[%s].label"%e}
row=lambda n,**k:{"role":"treeitem","id":"n:"+n,**k}
ok=lambda n:row(n,name="g3d-terms:status_ok",exact=False) if False else {"role":"treeitem","id":"n:"+n,"name":"g3d-terms:status_ok","exact":False}
canvas={"role":"application","name":"g3d-terms:preview_canvas"}
slider={"role":"slider","name":"g3d-terms:value_field"}
click=lambda t:{"do":"click","target":t}
expect=lambda t,**s:{"do":"expect","target":t,"state":s}
def settled(nodes):
    s=[expect(canvas,visible=True),expect(tab("artifact"),selected="true")]
    s+=[expect(ok(n),visible=True) for n in nodes]
    for k in("status_queued","status_computing","status_error","status_blocked"):
        s.append(expect({"role":"treeitem","name":"g3d-terms:"+k,"exact":False},visible=False))
    return s
def open_example(e):
    return [click(combo),click(opt(e)),click(tab("artifact"))]
def L(en,de):return {"en":en,"de":de}
NODES_MW=["amount","distance","box","inset","extrude","analysis","preview"]
NODES_BF=["size","radius","box","fillet","preview"]
def r(i,d,b,s):return{"id":i,"description":d,"budgetMs":b,"steps":s}
sel=[click(tab("artifact")),click(row("amount")),expect(row("amount"),selected="true"),click(tab("inspection")),expect(slider,value="0.1")]
edit=[{"do":"press","target":slider,"key":"ArrowRight"},expect(slider,value="0.11")]
rows=[
r("evaluate-mesh-workbench",L("The Mesh Workbench example evaluates: every graph node row reports Evaluated, none is queued, computing, blocked or in error, and the 3D viewport is shown","Das Beispiel Netzwerkstatt wird ausgewertet: jede Knotenzeile meldet Ausgewertet, keine ist in Warteschlange, in Berechnung, blockiert oder fehlerhaft, und die 3D-Ansicht ist sichtbar"),30000,open_example("mesh-workbench")+settled(NODES_MW)),
r("evaluate-box-fillet",L("The Box Fillet Preview example evaluates: every graph node row reports Evaluated, none is queued, computing, blocked or in error, and the 3D viewport is shown","Das Beispiel Kantenrundung Vorschau wird ausgewertet: jede Knotenzeile meldet Ausgewertet, keine ist in Warteschlange, in Berechnung, blockiert oder fehlerhaft, und die 3D-Ansicht ist sichtbar"),30000,open_example("box-fillet-preview")+settled(NODES_BF)),
r("edit",L("Editing the inset amount of the Mesh Workbench shows the new value and the graph evaluates again to Evaluated","Das Ändern des Einzugs in der Netzwerkstatt zeigt den neuen Wert, und der Graph wird erneut zu Ausgewertet berechnet"),30000,open_example("mesh-workbench")+settled(NODES_MW)+sel+edit+settled(["inset","extrude"])),
r("undo-redo",L("Undo reverts an edited inset amount and redo restores it, each from the history panel","Rückgängig stellt einen geänderten Einzug wieder her und Wiederholen setzt ihn erneut, jeweils im Verlaufspanel"),30000,open_example("mesh-workbench")+[expect(ok("inset"),visible=True)]+sel+edit+[click(tab("history")),click({"role":"button","id":"framework.history.undo.run"}),click(tab("inspection")),expect(slider,value="0.1"),click(tab("history")),click({"role":"button","id":"framework.history.redo.run"}),click(tab("inspection")),expect(slider,value="0.11")]),
r("export",L("Exporting the Box Fillet Preview downloads a non-empty STL file","Der Export der Kantenrundung Vorschau lädt eine nicht leere STL-Datei herunter"),30000,open_example("box-fillet-preview")+settled(NODES_BF)+[{"do":"download","target":canvas,"key":"ControlOrMeta+Shift+E","extension":".stl","minBytes":1000}]),
]
m["rows"]=keep+rows
json.dump(m,open(M,"w",encoding="utf8"),indent=2,ensure_ascii=False);open(M,"a").write("\n")
S=J+"🔣️.json"
s=json.load(open(S,encoding="utf8"))
s["journeys"]=[j for j in s["journeys"] if j["id"] in("mount","examples","inspection")]
base="✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/"
icons={"evaluate-mesh-workbench":"🧊️","evaluate-box-fillet":"📐️","edit":"✏️","undo-redo":"↩️","export":"📤️"}
core="✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/"
touch={
"evaluate-mesh-workbench":[core+"🎭️modes/✏️edit/🪟️windows/🕸️flow",core+"📌️panels/🗿️artifact"],
"evaluate-box-fillet":[core+"🎭️modes/✏️edit/🪟️windows/🕸️flow",core+"📌️panels/🗿️artifact"],
"edit":[core+"📌️panels/🔍️inspection",core+"🎮️commands/🩹️patch-flow-widgets"],
"undo-redo":[core+"📌️panels/🔍️inspection","🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🪟️panel"],
"export":[core+"🎮️commands/📤️export-document"]}
for i in icons:
    d=base+icons[i]+i+"/"
    import os;os.makedirs(R+d,exist_ok=True)
    open(R+d+"🟦️.ts","w",encoding="utf8").write('/** 🧭️ The `%s` journey of generation3d, in English and German, on this agent\'s serve instance.\n * @see ../../🔣️.json */\nimport { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";\n\nawait osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🔣️.json", "%s");\n'%(i,i))
    s["journeys"].append({"id":i,"file":d+"🟦️.ts","touches":touch[i]})
json.dump(s,open(S,"w",encoding="utf8"),indent=2,ensure_ascii=False);open(S,"a").write("\n")
