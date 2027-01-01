"""🎟️ Which waiting locks no Mac with a RUNNING sync holds (word of the coordinating session, 1 January 2027, 06:20): reads the answers of count-waiting-locks.py and each Mac's own record of its sync, leaves out the Macs whose sync is off (the flag drops for seconds in every round, so a Mac counts as off only when it never said on in 130 seconds and its record moved meanwhile; one whose record stands still is named and counts as running), and says for every free lock whether the own text of each resting Mac is secured. Writes 🗑️generated/locks-free-while-some-rest.json (free, wait, unsecured, protect). Lands nothing. Usage, from the checkout root: python3 -I locks-free-while-some-rest.py"""
import glob,hashlib,json,os,re,time
B=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";S=os.path.expanduser("~/.local/share/semio/own-texts-secured/");lock=lambda w:"Cargo.lock" if w=="." else w+"/Cargo.lock"
J=json.load(open(B+"locks-wait-full.json"));seen={};on=set()
for _ in range(26):
    for p in glob.glob("/Users/Shared/semio-store/v1/origins/g1-m*/attest.json"):
        try:d=json.load(open(p,encoding="utf8"))
        except ValueError:continue
        m=p.split("/")[-2];seen.setdefault(m,set()).add(d.get("wallMs"));d.get("sync") is True and on.add(m)
    time.sleep(5)
quiet=sorted(m for m in seen if len(seen[m])<2);off={m for m in seen if m not in on and m not in quiet}
have={m:{open(f,encoding="utf8").read().split("\n")[0] for f in glob.glob(S+m+"/*.path")} for m in off};free=[];wait={};bare={};protect={}
for w,L in J.items():
    M=set(re.findall(r"(g1-m\d\d): "," ".join(L)));run=sorted(M-off)
    if run:wait[w]=run;continue
    free.append(w);protect[w]=sorted(M&off);miss=[m for m in protect[w] if lock(w) not in have[m]]
    if miss:bare[w]=miss
json.dump({"at":time.strftime("%F %T"),"off":sorted(off),"free":free,"wait":wait,"unsecured":bare,"protect":protect},open(B+"locks-free-while-some-rest.json","w",encoding="utf8"),ensure_ascii=False)
print(f"sync off: {sorted(off)} | record stood still, counted as running: {quiet}\nfree {len(free)}, wait {len(wait)}, free but an own text not secured {len(bare)}: {list(bare.items())[:6]}")
