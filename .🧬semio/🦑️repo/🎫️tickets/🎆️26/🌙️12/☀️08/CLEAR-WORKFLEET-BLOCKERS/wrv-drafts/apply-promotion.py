"""WRV round 8: the promotion marker (a daemon adopts only a native record that a landed flight promoted). Idempotent."""
import json,os,hashlib
R="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/"
N=R+"🔄️native/"
S=N+"🧬️schema/🔣️.json";F=N+"🧪️tests/🧫️fixtures/🔣️.json";PY=N+"🧪️tests/🐍️.py"
PUB=N+"📤️publication/🦀️.rs";PUBT=N+"📤️publication/🧪️tests/🦀️.rs"
J=R+"🥾️entry/🟨️.mjs";T=R+"🥾️entry/🧪️tests/🟦️.ts"
def edit(p,old,new,marker=None,count=1):
    s=open(p,encoding="utf-8").read()
    if (marker or new) in s: return
    assert s.count(old)==count,(p,old[:70],s.count(old))
    open(p,"w",encoding="utf-8").write(s.replace(old,new))
def proof(target,sha,source,flight,at): return hashlib.sha256(f"promotion/v1\0{target}\0{sha}\0{source or ''}\0{flight}\0{at}".encode()).hexdigest()
# schema
edit(S,'"upgradeAfterMilliseconds": 120000,','"upgradeAfterMilliseconds": 120000, "promotion": {"file": "promoted.json", "maximumBytes": 2048, "proofPrefix": "promotion/v1"},','"promotion": {"file"')
edit(S,'    "Hold": {','''    "Promotion": {
      "type": "object",
      "required": ["version", "target", "sha256", "sourceDigest", "flight", "promotedAtMs", "proof"],
      "additionalProperties": false,
      "properties": {
        "version": {"const": 1},
        "target": {"type": "string", "pattern": "^[a-z0-9]+-[a-z0-9_]+$", "maxLength": 64},
        "sha256": {"$ref": "#/definitions/Sha256"},
        "sourceDigest": {"anyOf": [{"type": "null"}, {"$ref": "#/definitions/Sha256"}]},
        "flight": {"type": "string", "minLength": 1, "maxLength": 128},
        "promotedAtMs": {"type": "integer", "minimum": 1},
        "proof": {"$ref": "#/definitions/Sha256"}
      },
      "description": "EN: The marker `<record directory>/promoted.json` that a landed flight writes (the one verb `promote` of the boot program) for a published native binary; a daemon adopts only a record that carries a marker that holds: version 1, the target, the sha256 and the source digest of the record, and `proof` = sha256 of the UTF-8 text `promotion/v1`, target, sha256, source digest (empty when null), flight and promotedAtMs joined by NUL. Newer records without a marker are ignored and never cause a reload. The proof is tamper evidence of the written fields, not a signature: the authority is that only a landed flight runs the verb. DE: Die Markierung `<Datei-Ordner>/promoted.json`, die ein gelandeter Flug (das eine Verb `promote` des Boot-Programms) für eine veröffentlichte native Binärdatei schreibt; ein Daemon übernimmt nur einen Eintrag mit einer Markierung, die gilt: Version 1, Ziel, sha256 und Quellen-Digest des Eintrags und `proof` = sha256 des UTF-8-Textes `promotion/v1`, Ziel, sha256, Quellen-Digest (leer bei null), Flug und promotedAtMs, durch NUL verbunden. Neuere Einträge ohne Markierung werden übergangen und lösen nie einen Neustart aus."
    },
    "ProofCase": {
      "type": "object",
      "required": ["name", "target", "sha256", "sourceDigest", "flight", "promotedAtMs", "proof"],
      "properties": {"name": {"type": "string"}, "target": {"type": "string"}, "sha256": {"type": "string"}, "sourceDigest": {"type": ["string", "null"]}, "flight": {"type": "string"}, "promotedAtMs": {"type": "integer"}, "proof": {"type": "string"}}
    },
    "PromotionCase": {
      "type": "object",
      "required": ["name", "record", "marker", "holds"],
      "properties": {"name": {"type": "string"}, "record": {"type": "object", "required": ["target", "sha256", "sourceDigest"]}, "marker": {}, "holds": {"type": "boolean"}}
    },
    "Hold": {''','"ProofCase": {')
edit(S,'"required": ["targets", "digests", "upgrade", "hold", "bootstrap"],','"required": ["targets", "digests", "upgrade", "hold", "proof", "promotion", "bootstrap"],','"hold", "proof", "promotion", "bootstrap"')
edit(S,'        "hold": {"type": "array", "items": {"$ref": "#/definitions/HoldCase"}},','        "hold": {"type": "array", "items": {"$ref": "#/definitions/HoldCase"}},\n        "proof": {"type": "array", "items": {"$ref": "#/definitions/ProofCase"}},\n        "promotion": {"type": "array", "items": {"$ref": "#/definitions/PromotionCase"}},','"proof": {"type": "array"')
# UpgradeCase record items: promoted
s=open(S,encoding="utf-8").read()
old='"records": {"type": "array", "items": {"type": "object", "required": ["target", "sha256", "sourceDigest", "publishedAtMs"], "properties": {"publisher": {"type": "string"}}}},'
if old in s:
    s=s.replace(old,'"records": {"type": "array", "items": {"type": "object", "required": ["target", "sha256", "sourceDigest", "publishedAtMs", "promoted"], "properties": {"publisher": {"type": "string"}, "promoted": {"type": "boolean"}}}},')
    open(S,"w",encoding="utf-8").write(s)
# fixture
d=json.load(open(F,encoding="utf-8"))
if "proof" not in d:
    for row in d["upgrade"]:
        for r in row["records"]: r["promoted"]=True
    A,B,C="a"*64,"b"*64,"c"*64
    def row(name,installed,recs,expect,sha=None,mtime=100):
        return {"name":name,"target":"darwin-aarch64","nowMs":1000000000,"installed":{"sha256":installed,"mtimeMs":mtime,"sourceDigest":None},"records":[{"target":"darwin-aarch64","sha256":x[0],"sourceDigest":None,"publishedAtMs":x[1],"promoted":x[2]} for x in recs],"expect":{"action":expect,"sha256":sha}}
    d["upgrade"]+=[
     row("a newer record without a promotion is ignored",A,[(B,999999000,False)],"none"),
     row("the newest promoted record wins over a newer record without a promotion",A,[(C,999999500,False),(B,999999000,True)],"stage",B),
     row("the installed binary is the newest promoted record while a newer one waits for its promotion",B,[(C,999999500,False),(B,999999000,True)],"current"),
     row("a promoted record older than the installed file stays away",A,[(C,999999900,False),(B,999999000,True)],"current",None,999999800),
    ]
    fields=[("a promotion of a source built binary","darwin-aarch64","1"*64,"2"*64,"flight-86",1797290000000),("a promotion of a binary without sources","linux-x86_64","3"*64,None,"flight-87",1797290001000)]
    d["proof"]=[{"name":n,"target":t,"sha256":h,"sourceDigest":sd,"flight":f,"promotedAtMs":at,"proof":proof(t,h,sd,f,at)} for n,t,h,sd,f,at in fields]
    rec={"target":"darwin-aarch64","sha256":"1"*64,"sourceDigest":"2"*64}
    good={"version":1,"target":"darwin-aarch64","sha256":"1"*64,"sourceDigest":"2"*64,"flight":"flight-86","promotedAtMs":1797290000000}
    good["proof"]=proof("darwin-aarch64","1"*64,"2"*64,"flight-86",1797290000000)
    def bad(**kw):
        m=dict(good);m.update(kw);return m
    d["promotion"]=[
     {"name":"a marker that matches its record holds","record":rec,"marker":good,"holds":True},
     {"name":"no marker never holds","record":rec,"marker":None,"holds":False},
     {"name":"a marker with a changed proof does not hold","record":rec,"marker":bad(proof="9"*64),"holds":False},
     {"name":"a marker of another binary does not hold","record":rec,"marker":bad(sha256="4"*64,proof=proof("darwin-aarch64","4"*64,"2"*64,"flight-86",1797290000000)),"holds":False},
     {"name":"a marker of another target does not hold","record":rec,"marker":bad(target="linux-x86_64",proof=proof("linux-x86_64","1"*64,"2"*64,"flight-86",1797290000000)),"holds":False},
     {"name":"a marker of other sources does not hold","record":rec,"marker":bad(sourceDigest="5"*64,proof=proof("darwin-aarch64","1"*64,"5"*64,"flight-86",1797290000000)),"holds":False},
     {"name":"a marker of another version does not hold","record":rec,"marker":bad(version=2),"holds":False},
     {"name":"a marker whose fields were changed after its proof does not hold","record":rec,"marker":bad(flight="flight-99"),"holds":False},
     {"name":"a marker with an unknown member does not hold","record":rec,"marker":bad(extra=1),"holds":False},
    ]
    open(F,"w",encoding="utf-8").write(json.dumps(d,indent=2,ensure_ascii=False)+"\n")
print("part1 ok")
