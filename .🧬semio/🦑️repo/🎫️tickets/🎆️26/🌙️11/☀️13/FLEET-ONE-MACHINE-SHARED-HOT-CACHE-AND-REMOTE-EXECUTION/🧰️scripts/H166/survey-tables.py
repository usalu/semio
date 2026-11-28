"""H157: read-only survey of mutation leaf case tables against their fixture bundles (what 🗂️mutation-leaf-case-table checks)."""
import json,os,sys,unicodedata
ROOT="/Users/ueli/Documents/semio"
FACETS=["📸️snapshot","🦠️mutation","🔺️diff","🎯️outcome"]
fold=lambda n:unicodedata.normalize("NFC",n.replace("️",""))
tables=[l.rstrip("\n") for l in open(""+(sys.argv[1] if len(sys.argv)>1 and not sys.argv[1].startswith("-") else "/tmp/h157-tables.txt")+"",encoding="utf8")]
for t in tables:
    i=t.index("/🧬️schema/🧬️mutations/");root=t[:i];rest=t[i+len("/🧬️schema/🧬️mutations/"):];owner=rest[:-len("/🧪️tests/🔣️.cases.json")]
    cases=json.load(open(os.path.join(ROOT,t),encoding="utf8"))["cases"]
    leaf=os.path.join(ROOT,root,"🧪️tests/🧫️fixtures/🧬️mutations",owner)
    bundles=[];flat=[]
    if os.path.isdir(leaf):
        for e in sorted(os.listdir(leaf)):
            p=os.path.join(leaf,e)
            if os.path.isdir(p):
                (bundles if all(os.path.isdir(os.path.join(p,f)) for f in FACETS) else flat).append(e)
    lf={fold(c) for c in cases};bf={fold(b) for b in bundles}
    bad=[c for c in cases if fold(c) not in bf]+[b for b in bundles if fold(b) not in lf]
    if bad or "-v" in sys.argv: print("RED" if bad else "ok ",root[-60:],owner,"cases",len(cases),"bundles",len(bundles),"flat",flat[:3],"leafexists",os.path.isdir(leaf))
