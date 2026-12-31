"""🧱️ Writes one stage from given bytes: python3 -I stage-of.py <name> <title> <repository path>=<file with the bytes> … ; the base is live's text of this moment, a stage of that name must not exist, stage.json comes last. Lands nothing."""
import hashlib,json,os,sys
R="/Users/ueli/Documents/semio/";S=os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"-stage";assert not os.path.exists(S),"exists";bases={}
for a in sys.argv[3:]:
    p,f=a.split("=",1);b=open(f,"rb").read();live=open(R+p,"rb").read() if os.path.isfile(R+p) else None;assert b!=live,"already on live "+p
    q=S+"/tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"wb").write(b);bases[p]=hashlib.sha256(live).hexdigest() if live is not None else None
json.dump({"version":1,"id":sys.argv[1],"lane":"agent","after":[],"title":sys.argv[2],"bases":bases,"deletes":[]},open(S+"/.new","w",encoding="utf8"),ensure_ascii=False,indent=1);os.rename(S+"/.new",S+"/stage.json");print(sys.argv[1],{p[-50:]:"new" if h is None else h[:8] for p,h in bases.items()})
