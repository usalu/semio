"""🧨️ If m08 begins to send: which of its unsent texts would go over a different text on live, and which of them carry nothing of their own? Counts from the latest sort (sort-unsent.py m08) and saves live's present text of each such path with its checksum, so that the way back needs no search. Reads live only; writes below ~/.local/share/semio/m08-way-back-texts/. Usage: python3 -I m08-would-replace.py"""
import collections,hashlib,json,os,time
L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";rows=json.load(open(L+"m08-sorted.json"));W=L+"m08-way-back-texts/";os.makedirs(W,exist_ok=True);out=[];c=collections.Counter()
for r in rows:
    f=R+r["path"]
    if r["state"] in("on-live","new-file","text-missing") or not os.path.isfile(f):c["new or same: "+r["state"]]+=1;continue
    b=open(f,"rb").read();s=hashlib.sha256(b).hexdigest()
    if not os.path.isfile(W+s):open(W+s,"wb").write(b)
    out.append({"path":r["path"],"live":s,"m08":r["sha256"],"state":r["state"],"written":r["time"]});c["over live: "+r["state"]]+=1
json.dump({"at":time.time(),"rows":out},open(L+"m08-would-replace.json","w"),ensure_ascii=False);print(time.strftime("%T"),len(out),"would go over another text;",dict(c))
