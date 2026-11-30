"""H278: adds the four claim tools to the staged MCP build surface policy, their names and vectors to the golden fixture . usage: python3 edit-surface.py <mcp-module-dir>"""
import json,sys
mcp=sys.argv[1]
policy=mcp+"/🖼️assets/🏗️build-surface.json";golden=mcp+"/🧪️tests/🧫️fixtures/🏗️build-surface.json"
files={"add":{"en":"Files or folders to claim as an array of paths, relative to the checkout or absolute; a folder with a trailing slash claims everything below it.","de":"Zu beanspruchende Dateien oder Ordner als Array von Pfaden, relativ zum Checkout oder absolut; ein Ordner mit abschließendem Schrägstrich beansprucht alles darunter."},
 "release":{"en":"Files or folders to free as an array of paths, exactly as they were claimed.","de":"Freizugebende Dateien oder Ordner als Array von Pfaden, genau so, wie sie beansprucht wurden."},
 "who":{"en":"Files or folders to ask about as an array of paths, relative to the checkout or absolute.","de":"Abzufragende Dateien oder Ordner als Array von Pfaden, relativ zum Checkout oder absolut."}}
def positional(name):return '"positional": [{ "name": "files", "argv": true, "description": { "en": %s, "de": %s } }]'%(json.dumps(files[name]["en"],ensure_ascii=False),json.dumps(files[name]["de"],ensure_ascii=False))
rows=[
 '    { "operation": "claim", "subcommand": "add", "kind": "maintain", "flags": ["--note", "--json"], "bind": { "--json": true }, '+positional("add")+' },',
 '    { "operation": "claim", "subcommand": "release", "kind": "maintain", "flags": ["--fixed", "--json"], "bind": { "--json": true }, '+positional("release")+' },',
 '    { "operation": "claim", "subcommand": "list", "kind": "query", "flags": ["--json"], "bind": { "--json": true } },',
 '    { "operation": "claim", "subcommand": "who", "kind": "query", "flags": ["--json"], "bind": { "--json": true }, '+positional("who")+' },']
s=open(policy,encoding="utf8").read()
anchor='    { "operation": "scheduler", "subcommand": "status"'
assert s.count(anchor)==1
s=s.replace(anchor,"\n".join(rows)+"\n"+anchor)
tail=' } }\n  ]\n}\n'
assert s.endswith(tail)
excluded=[
 '    { "operation": "limits", "reason": { "en": "Checks source files against the line limit and compile units against the memory ceiling; not yet exposed as a tool.", "de": "Prüft Quelldateien gegen die Zeilengrenze und Kompilationseinheiten gegen die Speicher-Obergrenze; noch nicht als Werkzeug bereitgestellt." } }',
 '    { "operation": "fleet", "subcommand": "broken", "reason": { "en": "Sweeps the workspace for broken units and with --watch keeps sweeping until cancelled; the board is read with fleet status.", "de": "Durchsucht den Arbeitsbaum nach defekten Einheiten und sucht mit --watch bis zum Abbruch weiter; die Tafel liest man mit fleet status." } }']
s=s[:-len(tail)]+' } },\n'+",\n".join(excluded)+"\n  ]\n}\n"
json.loads(s)
open(policy,"w",encoding="utf8").write(s)
g=json.load(open(golden,encoding="utf8"));text=open(golden,encoding="utf8").read()
def vec(i,tool,arguments,valid,argv=None):
    row={"id":i,"tool":tool,"arguments":arguments,"valid":valid}
    if valid:row.update({"argv":argv,"environment":{},"agent":""})
    return row
new=[vec("claim-add-files","claim_add",{"files":["src/a.ts","pkg/"]},True,["claim","add","--json","--","src/a.ts","pkg/"]),
 vec("claim-add-note","claim_add",{"files":["src/a.ts"],"note":"wip"},True,["claim","add","--json","--note=wip","--","src/a.ts"]),
 vec("claim-add-no-files","claim_add",{},False),
 vec("claim-add-empty-files","claim_add",{"files":[]},False),
 vec("claim-release-fixed","claim_release",{"files":["src/a.ts"],"fixed":True},True,["claim","release","--json","--fixed","--","src/a.ts"]),
 vec("claim-release-no-files","claim_release",{},False),
 vec("claim-list","claim_list",{},True,["claim","list","--json"]),
 vec("claim-list-rejects-files","claim_list",{"files":["a.ts"]},False),
 vec("claim-who","claim_who",{"files":["src/a.ts"],"agent":"planner"},True,["claim","who","--json","--","src/a.ts"]),
 vec("claim-who-no-files","claim_who",{},False)]
new[-2]["agent"]="planner"
anchor='    {\n      "id": "session-open",'
assert text.count(anchor)==1
block=",\n".join("\n".join("    "+l for l in json.dumps(row,indent=2,ensure_ascii=False).splitlines()) for row in new)
text=text.replace(anchor,block+",\n"+anchor)
tools=sorted(g["tools"]+["claim_add","claim_release","claim_list","claim_who"])
old_tools=json.dumps(g["tools"],indent=2,ensure_ascii=False);new_tools=json.dumps(tools,indent=2,ensure_ascii=False)
indent=lambda t:"\n".join(("  "+l if i else l) for i,l in enumerate(t.splitlines()))
assert text.count(indent(old_tools))==1
text=text.replace(indent(old_tools),indent(new_tools))
json.loads(text)
open(golden,"w",encoding="utf8").write(text)
g=json.loads(text)
print("ok",len(g["tools"]),len(g["vectors"]))
