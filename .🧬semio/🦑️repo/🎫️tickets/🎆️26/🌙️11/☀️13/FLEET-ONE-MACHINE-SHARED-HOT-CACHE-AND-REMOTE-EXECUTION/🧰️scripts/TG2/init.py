"""Initialises the TG2 stage: copies each base file (TG1 tree where TG1 holds it, else live) into tree/ and base/<sha256>, writes stage.json. Writes only below /Users/ueli/semio-wave-sp/1205/TG2."""
import hashlib,json,os,shutil,sys
LIVE="/Users/ueli/Documents/semio"
TG1="/Users/ueli/semio-wave-sp/1205/TG1"
OUT="/Users/ueli/semio-wave-sp/1205/TG2"
assert os.path.realpath(OUT).startswith("/Users/ueli/semio-wave-sp/1205/")
LAND="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land"
FILES=[
 LAND+"/📒️baseline/🟦️.ts",
 LAND+"/📒️baseline/🔬️typecheck/🟦️.ts",
 LAND+"/📒️baseline/🧬️schema/🔣️.json",
 LAND+"/📒️baseline/🧪️tests/🟦️.ts",
 LAND+"/📒️baseline/🧪️tests/🔬️typecheck/🟦️.ts",
 LAND+"/🔬️gates/🟦️.ts",
 LAND+"/📖️texts/🔣️.json",
 LAND+"/📖️texts/🟦️.ts",
 LAND+"/🧬️schema/🔣️.json",
 LAND+"/🧪️tests/🚫️unanswered-test-file/🟦️.ts",
 LAND+"/🧪️tests/🚫️unanswered-test-file/🐍️.py",
 LAND+"/🧪️tests/🚫️unanswered-test-file/🔣️.json",
]
os.makedirs(OUT+"/base",exist_ok=True)
bases={}
for f in FILES:
    src=TG1+"/tree/"+f
    if not os.path.exists(src):src=LIVE+"/"+f
    data=open(src,"rb").read();sha=hashlib.sha256(data).hexdigest()
    bases[f]=sha
    open(OUT+"/base/"+sha,"wb").write(data)
    dst=OUT+"/tree/"+f;os.makedirs(os.path.dirname(dst),exist_ok=True)
    open(dst,"wb").write(data)
    print(("TG1 " if src.startswith(TG1) else "live"),f[-60:])
json.dump({"version":1,"id":"TG2","lane":"TG2","title":"x","after":["TG1"],"bases":bases,"deletes":[]},open(OUT+"/stage.json","w"),ensure_ascii=False,indent=2)
