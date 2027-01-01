import json,os,sys,time,glob
S=os.path.expanduser("~/.local/share/semio/trial-memory-15/");wait=time.time()+7200
while not os.path.isdir(S[:-1]) and time.time()<wait:time.sleep(1)
print('folder there:',os.path.isdir(S[:-1]),time.strftime('%T'),flush=True)
end=time.time()+9000;last={};gap={};seen={}
while time.time()<end and os.path.isdir(S[:-1]):
    for lab in[open(S+"now").read()] if os.path.exists(S+"now") else []:
        f=S+"mac/store/v1/origins/scratch-memory/activity.json"
        try:d=json.load(open(f))
        except Exception:continue
        k=(lab,d["startedMs"]);now=time.time()
        if last.get(k,(None,))[0]!=d["wallMs"]:
            if k in last:
                g=now-last[k][1]
                if g>gap.get(k,(0,))[0]:gap[k]=(g,d["stage"],time.strftime("%T"));print(lab,"longest time without a new beat so far",round(g),"s, then stage",d["stage"],time.strftime("%T"),flush=True)
            else:
                try:g=now-os.stat(S+"mac/daemon.log").st_birthtime;gap[k]=(g,"from the start to the first beat seen: "+d["stage"],time.strftime("%T"));print(lab,"first beat",round(g),"s after the start, stage",d["stage"],time.strftime("%T"),flush=True)
                except OSError:pass
            last[k]=(d["wallMs"],now)
        seen.setdefault(k,set()).add(d["stage"])
    time.sleep(2)
print("end",{str(k):(round(v[0]),v[1]) for k,v in gap.items()})
