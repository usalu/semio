"""🗻️ Builds stale-mounted-stage from g1-m03's texts of 21 December, whose three files differ from live by this change only: a stale storage folder is kept while a volume may be mounted below it, and an unread image inventory is an error, never "nothing mounted"."""
import hashlib,json,os
R="/Users/ueli/Documents/semio/";P="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/";M=os.path.expanduser("~/.local/share/semio/m03-lost-changes/m03/");D=os.path.expanduser("~/.local/share/semio/stale-mounted-stage/");B={}
for p in("🩹️stale/🟦️.ts","🩹️stale/🧪️tests/🟦️.ts","🔌️backends/🍎️mounted-image/📐️geometry/🟦️.ts"):
    o=open(R+P+p,"rb").read();n=open(M+P+p,"rb").read();assert o!=n;q=D+"tree/"+P+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"wb").write(n);B[P+p]=hashlib.sha256(o).hexdigest()
json.dump({"version":1,"id":"stale-mounted","lane":"agent","title":"A stale storage folder is kept while a volume may be mounted below it","after":[],"bases":B,"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1);print(len(B),"files")
