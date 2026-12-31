#!/usr/bin/env python3
"""🪞 live-side.py <name> <test file>...: lays `<name>-live-CHECK-ONLY-stage`, which holds live's own text of these test files and nothing else, so the light way runs them on live. Never landed. An existing stage of that name is refused."""
import hashlib,json,os,shutil,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/")
if len(sys.argv)<3:sys.exit(__doc__)
n=sys.argv[1]+"-live-CHECK-ONLY-stage";assert not os.path.exists(S+n),"there already: "+n
for f in sys.argv[2:]:os.makedirs(os.path.dirname(S+n+"/tree/"+f),exist_ok=True);shutil.copyfile(L+f,S+n+"/tree/"+f)
json.dump(dict(version=1,id=n,lane="agent",title="CHECK ONLY: live's side of "+sys.argv[1],bases={f:hashlib.sha256(open(L+f,"rb").read()).hexdigest() for f in sys.argv[2:]},deletes=[]),open(S+n+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print(n)
