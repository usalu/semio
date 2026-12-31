"""🏷️ Says whether the hub's running scheduler has loaded a landed stage: every file of the stage that its runtime closure names must carry live's checksum there. Reads only. Usage: python3 -I scheduler-loaded.py <stage>; exit 0 loaded, 1 not, 2 no file of the stage is in the closure."""
import hashlib,json,os,sys
R=os.path.expanduser("~/Documents/semio/");d={k.replace(R,"",1):v for k,v in json.load(open(R+".cache/f/sidecars/scheduler.runtime-closure.json")).items()};B=json.load(open(os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/stage.json"))["bases"];p=[k for k in B if k in d]
if not p:print("no file of the stage in the closure");sys.exit(2)
old=[k for k in p if d[k]!=hashlib.sha256(open(R+k,"rb").read()).hexdigest()];print(("loaded" if not old else "NOT loaded")+f", {len(p)-len(old)} of {len(p)} files");sys.exit(1 if old else 0)
