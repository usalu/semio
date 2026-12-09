import json,os,shutil,hashlib,re,sys
R="/Users/ueli/Documents/semio/"
S="/Users/ueli/semio-wave-sp/1207/OF2/a/"
M="🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/"
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧬️schema/"
CAT=M+"📇️catalogue/🔣️.json"
COL=M+"🛰️collector/🧬️schema/🔣️.json"
TST=M+"🛰️collector/🧪️tests/🟦️.ts"
FS=F+"🔣️.json"
NEW=[
("no-endpoint","no execution endpoint","kein Ausführungsendpunkt"),
("no-credential","no fleet credential","kein Flottenzugang"),
("inputs-too-large","inputs too large to ship","Eingaben zu groß zum Versenden"),
("unreadable-input","an input was unreadable","eine Eingabe war nicht lesbar"),
("no-compatible-worker","no compatible worker","kein passender Worker"),
("toolchain-missing","compiler identity unknown","Compiler-Identität unbekannt"),
("path-dependent-output","result depends on the path","Ergebnis hängt vom Pfad ab"),
("remote-failed-local-redo","failed there, compiled again here","dort gescheitert, hier erneut kompiliert"),
("crate-type","crate type is linked here","Crate-Typ wird hier gelinkt"),
("source-kind","source is not a Rust file","Quelle ist keine Rust-Datei"),
("final-wait","no machine had the memory in time","keine Maschine hatte rechtzeitig Speicher"),
("beyond-host-local","beyond the host, compiled here alone","über dem Host-Speicher, hier allein kompiliert"),
("deadline","the fleet missed its deadline","die Flotte verpasste ihre Frist"),
("operation-lost","the operation was lost","die Operation ging verloren"),
("silent","the fleet went silent","die Flotte blieb stumm"),
("requeue","requeued without another machine","neu eingereiht ohne andere Maschine"),
("breaker-open","the endpoint breaker is open","der Endpunkt-Unterbrecher ist offen"),
]
ANOM=["deadline","operation-lost","requeue","breaker-open","no-compatible-worker","path-dependent-output"]
def put(rel,text):
    p=S+"tree/"+rel;os.makedirs(os.path.dirname(p),exist_ok=True);open(p,"w").write(text)
def base(rel):
    b=open(R+rel,"rb").read();h=hashlib.sha256(b).hexdigest()
    os.makedirs(S+"base",exist_ok=True);open(S+"base/"+h,"wb").write(b);return h,b.decode()
bases={}
h,t=base(CAT);bases[CAT]=h
rows="".join('''    {
      "id": "exec.decline.%s",
      "kind": "counter",
      "unit": "count",
      "scope": "origin",
      "source": "offload-reasons",
      "label": {
        "en": "Offload declined: %s",
        "de": "Auslagerung abgelehnt: %s"
      }
    },
'''%(n,e,d) for n,e,d in NEW)
anchor='''    {
      "id": "exec.decline.other",'''
assert t.count(anchor)==1
put(CAT,t.replace(anchor,rows+anchor))
h,t=base(COL);bases[COL]=h
a='            "exec.decline.incomplete-inputs",\n'
assert t.count(a)==1
put(COL,t.replace(a,a+"".join('            "exec.decline.%s",\n'%n for n,_,_ in NEW)))
h,t=base(FS);bases[FS]=h
b2='      "exec.decline.other"\n'
assert t.count('      "exec.decline.incomplete-inputs",\n      "exec.decline.other",\n')==1
t=t.replace('      "exec.decline.incomplete-inputs",\n      "exec.decline.other",\n','      "exec.decline.incomplete-inputs",\n'+"".join('      "exec.decline.%s",\n'%n for n,_,_ in NEW)+'      "exec.decline.other",\n')
a='      "exec.decline.unmapped-path",\n      "exec.decline.other"\n     ],'
assert t.count(a)==1
t=t.replace(a,'      "exec.decline.unmapped-path",\n'+"".join('      "exec.decline.%s",\n'%n for n in ANOM)+'      "exec.decline.other"\n     ],')
put(FS,t)
h,t=base(TST);bases[TST]=h
json.dump({"version":1,"id":"OF2a","lane":"H403","title":"Every offload decline and fall-back reason has its own rate id (deadline, lost operation, no compatible worker and the rest no longer hide in exec.decline.other)","bases":bases,"deletes":[]},open(S+"stage.json","w"),ensure_ascii=False,indent=1)
print("ok",len(NEW))
