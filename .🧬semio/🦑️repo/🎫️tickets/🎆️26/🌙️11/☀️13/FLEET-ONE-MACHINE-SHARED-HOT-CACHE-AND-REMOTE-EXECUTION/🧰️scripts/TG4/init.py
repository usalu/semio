"""Initialises the TG4 stage: copies each modified file from the TG2b tree into tree/ and base/<sha256> (the base is the TG2b tree file: a chain base). Writes only below /Users/ueli/semio-wave-sp/1205/TG4."""
import hashlib,json,os
TG2B="/Users/ueli/semio-wave-sp/1205/TG2b"
OUT="/Users/ueli/semio-wave-sp/1205/TG4"
assert os.path.realpath(OUT)==OUT
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land"
MOD=[L+"/📒️baseline/🟦️.ts",L+"/📒️baseline/🔬️typecheck/🟦️.ts",L+"/📒️baseline/🧬️schema/🔣️.json",L+"/📒️baseline/🧪️tests/🟦️.ts",L+"/🔬️gates/🟦️.ts"]
NEW=[L+"/📒️baseline/🎲️flake/🟦️.ts",L+"/📒️baseline/🧪️tests/🎲️flake/🟦️.ts",L+"/📒️baseline/🧪️tests/🎲️flake/🔣️.json",L+"/📒️baseline/🧪️tests/🎲️flake/🐍️.py"]
os.makedirs(OUT+"/base",exist_ok=True);bases={}
for f in MOD:
    data=open(TG2B+"/tree/"+f,"rb").read();sha=hashlib.sha256(data).hexdigest();bases[f]=sha
    open(OUT+"/base/"+sha,"wb").write(data)
    dst=OUT+"/tree/"+f
    if not os.path.exists(dst):
        os.makedirs(os.path.dirname(dst),exist_ok=True);open(dst,"wb").write(data)
for f in NEW:bases[f]=None
if not os.path.exists(OUT+"/stage.json"):
    json.dump({"version":1,"id":"TG4","lane":"TG4","title":"x","after":["TG2b"],"bases":bases,"deletes":[]},open(OUT+"/stage.json","w"),ensure_ascii=False,indent=2)
print("ok")
