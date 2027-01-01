"""🧱 Lays the stage `real-cargo-tests-bring-their-own-store-stage` from live's text: the tests that build with real Cargo keep their objects in a store of their own, not in the machine's. usage, from the checkout root: python3 -I lay-own-store-stage.py"""
import hashlib,json,os,shutil,sys
NAME="real-cargo-tests-bring-their-own-store-stage";S=os.path.expanduser("~/.local/share/semio/"+NAME)
U="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/"
row=[("SEMIO_UNIT_CACHE_ROOT:cache,",'SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_CAS_ROOT:cache+"-objects",')]
edits={U+"🕰️freshness/🟦️.ts":row,U+"🌱️incremental/🟦️.ts":row}
if os.path.exists(S):
 if json.load(open(S+"/stage.json"))["id"]!=NAME:sys.exit("other stage")
 shutil.rmtree(S)
os.makedirs(S+"/base");bases={}
for path,pairs in edits.items():
 raw=open(path,"rb").read();digest=hashlib.sha256(raw).hexdigest();open(S+"/base/"+digest,"wb").write(raw);bases[path]=digest;text=raw.decode()
 for old,new in pairs:
  if text.count(old)!=1:sys.exit(f"{path}: {text.count(old)} matches")
  text=text.replace(old,new)
 os.makedirs(os.path.dirname(S+"/tree/"+path),exist_ok=True);open(S+"/tree/"+path,"w",encoding="utf8").write(text)
json.dump({"version":1,"id":NAME,"lane":"agent","title":"Tests that build with real Cargo keep their objects in a store of their own","bases":bases,"deletes":[]},open(S+"/stage.json","w"),ensure_ascii=False,indent=1);print(S)
