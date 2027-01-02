#!/usr/bin/env python3
"""🧽️ clean-copy.py <stage>: a copy `<stage>-clean-CHECK-ONLY-stage` with only the fields that `repo stage …` knows (our own notes such as laidBy are refused there), on hold, for trials alone. Prints its path."""
import json,os,shutil,subprocess,sys
S=os.path.expanduser("~/.local/share/semio/");n=sys.argv[1];assert n.endswith("-stage");c=n[:-6]+"-clean-CHECK-ONLY";t=S+c+"-stage";shutil.rmtree(t,ignore_errors=True);shutil.copytree(S+n+"/tree",t+"/tree");d=json.load(open(S+n+"/stage.json",encoding="utf8"))
json.dump({**{k:d[k] for k in("version","lane","title","deletes","bases") if k in d},"id":c,"after":[]},open(t+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);subprocess.run([sys.executable,"-I",os.path.dirname(os.path.abspath(__file__))+"/held.py","--hold",c+"-stage","check only, never to land"],stdout=subprocess.DEVNULL);print(t)
