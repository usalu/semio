"""🏷️ Says whether the hub's running scheduler has loaded the text of refusal-names-its-cause (1a); only then may workers-name-what-withholds (1b) land. Reads only. Exit 0 loaded, 1 not."""
import hashlib,json,os,sys
R=os.path.expanduser("~/Documents/semio/");d=json.load(open(R+".cache/f/sidecars/scheduler.runtime-closure.json"));p=[k for k in d if "withheld/" in k and k.endswith(".json")]
ok=bool(p) and os.path.exists(os.path.join(R,p[0])) and d[p[0]]==hashlib.sha256(open(os.path.join(R,p[0]),"rb").read()).hexdigest()
print("1a loaded" if ok else "1a NOT loaded");sys.exit(0 if ok else 1)
