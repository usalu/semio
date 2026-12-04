"""N3: copies the shared files `repo check` touches from live into the stage and applies the anchored edits (catalogue entry and flags, operation-name enum, requires and scoping fixtures, free-verb lists of the command selection, MCP tool and vectors, build suite). usage: python3 edit-shared.py <stage-tree>"""
import json,os,shutil,sys
ROOT="/Users/ueli/Documents/semio";TREE=sys.argv[1]
M="🧰️framework/🛍️products/🦑️repo/🔨️modules";B=M+"/📚️library/🏗️build"
FILES=[B+"/⚙️operations/🔣️catalog.json",B+"/⚙️operations/🧬️schema/🔣️.json",B+"/⚙️operations/🧪️tests/🛗️requires/🔣️.json",B+"/⚙️operations/🧪️tests/🧫️fixtures/🧭️scoping/🔣️.json",B+"/⌨️command/🧭️selection/🔣️.json",B+"/⌨️command/🧭️selection/🧬️schema/🔣️.json",M+"/🔌️mcp/🖼️assets/🏗️build-surface.json",M+"/🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json",B+"/📜️script.ts",B+"/🗂️suites/🔣️.json"]
for f in FILES:
    os.makedirs(os.path.dirname(os.path.join(TREE,f)),exist_ok=True);shutil.copyfile(os.path.join(ROOT,f),os.path.join(TREE,f))
def edit(path,fn):
    p=os.path.join(TREE,path);s=open(p,encoding="utf8").read();t=fn(s);assert t!=s,path;open(p,"w",encoding="utf8").write(t)
def once(s,old,new):
    assert s.count(old)==1,(old,s.count(old));return s.replace(old,new)
ENTRY={"name":"check","kernel":"runtime","requires":"none","synopsis":"check [--json] [--strict] [--] <path>...",
 "summary":{"en":"Check the files about to be saved or landed, in seconds and without a graph build or a compile: every import and module specifier of a TypeScript or JavaScript source against the real resolver (relative paths, tsconfig aliases, package exports, emoji paths), the mod and use crate paths and the workspace membership of a Rust source, the owner registry rows and the routing of a test file or suite table.",
  "de":"Prüft die Dateien, die gleich gespeichert oder gelandet werden, in Sekunden und ohne Graphaufbau oder Kompilierung: jeden Import und Modul-Specifier einer TypeScript- oder JavaScript-Quelle gegen den echten Resolver (relative Pfade, tsconfig-Aliase, Paket-Exporte, Emoji-Pfade), die mod- und use-crate-Pfade und die Workspace-Mitgliedschaft einer Rust-Quelle, die Zeilen des Eigentümerregisters und das Routing einer Testdatei oder Suite-Tabelle."},
 "dryRun":False,"progress":False,"cancellable":True,"flags":["--json","--strict"],
 "examples":[
  {"command":"repo check path/to/edited/file.ts","description":{"en":"Check one file: unresolved imports and specifiers, a stale registry row, a test file no suite routes; exit 1 on an error.","de":"Prüft eine Datei: unaufgelöste Importe und Specifier, eine veraltete Registerzeile, eine Testdatei, die keine Suite routet; Exit 1 bei einem Fehler."}},
  {"command":"repo check --json --strict a.ts b/lib.rs","description":{"en":"Typed result for several files; a warning fails the call too.","de":"Typisiertes Ergebnis für mehrere Dateien; auch eine Warnung lässt den Aufruf scheitern."}},
  {"command":"repo check 📋️build-owners.json","description":{"en":"List the rows of the owner registry whose root or manifest no longer exists.","de":"Listet die Zeilen des Eigentümerregisters auf, deren Wurzel oder Manifest nicht mehr existiert."}}],
 "notes":[
  {"en":"Nothing is built or compiled and no project graph is read: a file costs one read of itself plus the directory entries its specifiers point at, so a call takes a fraction of a second. TypeScript and JavaScript specifiers (static, dynamic and require) resolve like the compiler's bundler resolution: extension swaps (.js to .ts), index files, package.json entry fields, tsconfig paths and baseUrl through extends, package imports and exports with the conditions types, import, bun, node, module and default, node_modules folders above the file and @types; node: and bun: built-ins and URL schemes are no files. Names match case and normalisation exactly, so a case mismatch or a missing emoji variation selector is refused and the near entry is named; without any node_modules folder above the file, package specifiers are reported as unchecked warnings.",
   "de":"Nichts wird gebaut oder kompiliert und kein Projektgraph gelesen: Eine Datei kostet einen Lesezugriff auf sich selbst und die Verzeichniseinträge, auf die ihre Specifier zeigen, ein Aufruf dauert also Bruchteile einer Sekunde. Specifier in TypeScript und JavaScript (statisch, dynamisch und require) werden wie die Bundler-Auflösung des Compilers aufgelöst: Endungstausch (.js zu .ts), Index-Dateien, package.json-Einstiegsfelder, tsconfig-paths und baseUrl über extends, Paket-imports und -exports mit den Bedingungen types, import, bun, node, module und default, node_modules-Ordner oberhalb der Datei und @types; node:- und bun:-Built-ins und URL-Schemata sind keine Dateien. Namen müssen in Groß-/Kleinschreibung und Normalisierung genau passen, daher werden ein Schreibweisenfehler oder ein fehlender Emoji-Variationsselektor abgelehnt und der nahe Eintrag genannt; ohne node_modules-Ordner oberhalb der Datei werden Paket-Specifier als ungeprüfte Warnungen gemeldet."},
  {"en":"A Rust source is read for mod declarations (the path attribute, name.rs, name/mod.rs, inline modules; a mod guarded by cfg is skipped) and for use crate:: paths down to the item, in the crate whose manifest lies in a folder above the file or in its packages/rust folder; a crate is a member when its Cargo workspace lists it. A test source is refused when no suite of its module's route table runs it, and a suite table is compared with its module's test files. Exit code: 0 clean (warnings too, unless --strict), 1 error, 2 usage, 130 cancelled.",
   "de":"Eine Rust-Quelle wird auf mod-Deklarationen (das path-Attribut, name.rs, name/mod.rs, Inline-Module; ein mit cfg geschütztes mod wird übersprungen) und auf use-crate::-Pfade bis zum Element gelesen, in der Crate, deren Manifest in einem Ordner oberhalb der Datei oder in dessen Ordner packages/rust liegt; eine Crate ist Mitglied, wenn ihr Cargo-Workspace sie aufführt. Eine Testquelle wird abgelehnt, wenn keine Suite der Routentabelle ihres Moduls sie ausführt, und eine Suite-Tabelle wird mit den Testdateien ihres Moduls verglichen. Exit-Code: 0 sauber (auch mit Warnungen, außer mit --strict), 1 Fehler, 2 Aufruf, 130 abgebrochen."}]}
def fmt(entry):
    lines=json.dumps(entry,ensure_ascii=False,indent=2).splitlines()
    return "\n".join("    "+l for l in lines)
def catalog(s):
    anchor='    {\n      "name": "exec",'
    s=once(s,anchor,fmt(ENTRY)+",\n"+anchor)
    s=once(s,'"list", "land", "limits", "claim"],'.replace('"list", ',''),'"land", "limits", "claim", "check"],')
    s=once(s,'"operations": ["doctor", "bench", "limits"],\n      "description": { "en": "doctor, bench latency: exit with status 1 for warnings as well as errors.", "de": "doctor, bench latency: beendet sich mit Status 1 auch bei Warnungen, nicht nur bei Fehlern." }','"operations": ["doctor", "bench", "limits", "check"],\n      "description": { "en": "doctor, bench latency, check: exit with status 1 for warnings as well as errors.", "de": "doctor, bench latency, check: beendet sich mit Status 1 auch bei Warnungen, nicht nur bei Fehlern." }')
    return s
edit(FILES[0],catalog)
edit(FILES[1],lambda s:once(s,'"limits", "exec"','"limits", "check", "exec"') if '"limits", "exec"' in s else once(s,'"limits", ','"limits", "check", '))
def requires(s):
    return once(s,'"limits", "reset"','"limits", "check", "reset"')
edit(FILES[2],requires)
def scoping(s):
    return once(s,'"noteCount": 57','"noteCount": 59')
edit(FILES[3],scoping)
def free(s):
    return once(s,'      "land",\n      "limits"\n','      "land",\n      "limits",\n      "check"\n')
edit(FILES[4],free)
edit(FILES[5],lambda s:once(s,'"land", "limits"]}','"land", "limits", "check"]}'))
desc={"en":"Source files as an array of paths, relative to the checkout or absolute; each is checked in seconds without a graph build or a compile: import and module specifiers against the real resolver, Rust mod and use crate paths, crate registration, owner registry rows and test routing (the result lists one row per file with its findings, severity, line and subject).","de":"Quelldateien als Array von Pfaden, relativ zum Checkout oder absolut; jede wird in Sekunden ohne Graphaufbau oder Kompilierung geprüft: Import- und Modul-Specifier gegen den echten Resolver, Rust-mod- und use-crate-Pfade, Crate-Registrierung, Zeilen des Eigentümerregisters und Test-Routing (das Ergebnis führt eine Zeile je Datei mit ihren Befunden, Schweregrad, Zeile und Gegenstand auf)."}
def surface(s):
    row='    { "operation": "check", "kind": "query", "flags": ["--strict", "--json"], "bind": { "--json": true }, "positional": [{ "name": "files", "argv": true, "description": { "en": %s, "de": %s } }] },\n'%(json.dumps(desc["en"],ensure_ascii=False),json.dumps(desc["de"],ensure_ascii=False))
    anchor='    { "operation": "claim", "subcommand": "add"'
    return once(s,anchor,row+anchor)
edit(FILES[6],surface)
def vec(i,tool,arguments,valid,argv=None):
    r={"id":i,"tool":tool,"arguments":arguments,"valid":valid}
    if valid:r.update({"argv":argv,"environment":{},"agent":""})
    return r
vectors=[vec("check-basic","check",{"files":["a/one.ts"]},True,["check","--json","--","a/one.ts"]),vec("check-strict","check",{"files":["a.ts","b.rs"],"strict":True},True,["check","--json","--strict","--","a.ts","b.rs"]),vec("check-no-files","check",{},False),vec("check-empty-files","check",{"files":[]},False)]
def golden(s):
    g=json.loads(s)
    anchor='    {\n      "id": "typecheck-basic",'
    assert s.count(anchor)==1
    block=",\n".join("\n".join("    "+l for l in json.dumps(row,indent=2,ensure_ascii=False).splitlines()) for row in vectors)
    s=s.replace(anchor,block+",\n"+anchor)
    tools=sorted(g["tools"]+["check"])
    old=json.dumps(g["tools"],indent=2,ensure_ascii=False);new=json.dumps(tools,indent=2,ensure_ascii=False)
    ind=lambda t:"\n".join(("  "+l if i else l) for i,l in enumerate(t.splitlines()))
    assert s.count(ind(old))==1
    s=s.replace(ind(old),ind(new));json.loads(s);return s
edit(FILES[7],golden)
def script(s):
    anchor='  if(diagnostic[0]==="claim"){'
    code='  if(diagnostic[0]==="check"){const{buildInvocationRequestsHelpV1}=await import("./🧭️invocation/🟦️.ts");if(buildInvocationRequestsHelpV1(diagnostic)){const{buildHelpForArgumentsV1}=await import("./⚙️operations/📖️help/🟦️.ts");writeResultLineV1(buildHelpForArgumentsV1(diagnostic,diagnosticEnvironment));return;}const{runFileCheckCommandV1}=await import("./🔎️file-check/⌨️command/🟦️.ts"),interrupt=new AbortController(),stop=()=>interrupt.abort();process.once("SIGINT",stop);try{process.exitCode=await runFileCheckCommandV1(root,diagnostic.slice(1),{environment:diagnosticEnvironment,write:writeResultLineV1,signal:interrupt.signal});}finally{process.off("SIGINT",stop);}return;}\n'
    return once(s,anchor,code+anchor)
edit(FILES[8],script)
def suites(s):
    anchor='    {\n      "id": "build-parsers",'
    row='    {\n      "id": "build-file-check",\n      "budgetMs": 300000,\n      "typecheck": "none",\n      "trees": [\n        "🔎️file-check"\n      ],\n      "platforms": [\n        "darwin",\n        "linux",\n        "win32"\n      ]\n    },\n'
    return once(s,anchor,row+anchor)
edit(FILES[9],suites)
print("edited",len(FILES))
