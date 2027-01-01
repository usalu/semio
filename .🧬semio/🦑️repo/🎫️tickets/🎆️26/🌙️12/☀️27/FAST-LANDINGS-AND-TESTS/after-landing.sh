#!/bin/zsh
# 🛬️ after-landing.sh <stage> <minutes of watching> <machine>...: waits until the stage is live, then watches the roles, the readiness and the promoted tools of all machines, and asks each named machine every minute for the stage's files. Few lines: the state of the arrival once a round when it changed, every failed start, every promotion.
T=${0:A:h}; n=$1; m=$2; shift 2; cd $HOME/Documents/semio
python3 -I -u - "$n" <<'P' || exit 1
import json,os,hashlib,sys,time
S=os.path.expanduser("~/.local/share/semio/"+sys.argv[1]+"/");L=os.path.expanduser("~/Documents/semio/");sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;w={p:sha(S+"tree/"+p) for p in json.load(open(S+"stage.json"))["bases"]};end=time.time()+1500
while any(sha(L+p)!=h for p,h in w.items()):
    if time.time()>end:print("NOT LIVE AFTER 25 MINUTES");sys.exit(1)
    time.sleep(2)
print(time.strftime("%T"),"LIVE",sys.argv[1],flush=True)
P
python3 -I -u $T/🗑️generated/roles-watch.py $m | grep --line-buffered -vE 'state backoff exit 0|machines watched' &
sleep 20; python3 -I -u - "$T" "$n" "$@" <<'P'
import subprocess,sys,time
T,n,*M=sys.argv[1:];end=time.time()+1600;last=None
while M and time.time()<end:
    o=subprocess.run([sys.executable,"-I",T+"/arrived.py","0.01",n,"","--",*M],capture_output=True,text=True).stdout;done=[x.split()[1] for x in o.split("\n") if x.endswith("HAS ALL")];M=[m for m in M if m not in done]
    if M!=last:print(time.strftime("%T"),"ARRIVED EVERYWHERE" if not M else f"missing on {len(M)}: "+" ".join(m[3:] for m in M),flush=True);last=list(M)
if M:print(time.strftime("%T"),"STILL MISSING:",*M,flush=True)
P
wait
