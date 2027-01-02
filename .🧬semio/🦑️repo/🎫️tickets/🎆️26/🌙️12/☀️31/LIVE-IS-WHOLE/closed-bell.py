"""🔔️ Rings (prints and ends) when the lock watcher newly finds the hub's, the root's or the framework's lock out of date, or finds other lines missing in one than at the start; also when twenty or more other workspaces newly lack the same line; says which manifest asks for which line. Reads .cache/f/lock-watch/state.json every 20 seconds, asks nobody. A lock that gets whole is told as well. Usage, from the checkout root: python3 -I closed-bell.py [hours, 10]"""
import json,sys,time
W=("🌎️hub",".","🧰️framework");P=".cache/f/lock-watch/state.json";REST="a line that twenty or more other workspaces lack"
def look():
    while True:
        try:s=json.load(open(P,encoding="utf8"))["workspaces"];return {**{w:sorted((s.get(w) or {}).get("lines") or []) for w in W},REST:sorted({l for w,v in s.items() if w not in W for l in v.get("lines") or [] if sum(l in (u.get("lines") or []) for u in s.values())>=20})}
        except (ValueError,OSError):time.sleep(2)
was=look();end=time.time()+3600*float((sys.argv[1:] or ["10"])[0]);print(time.strftime("%T"),"watching; out of date now:",{w:len(l) for w,l in was.items() if l},flush=True)
while time.time()<end:
    time.sleep(20);now=look()
    for w in (*W,REST):
        if now[w]!=was[w]:
            new=[l for l in now[w] if l not in was[w]];print(time.strftime("%F %T"),w,"CLOSED for --locked:" if new else "a missing line is there now;" if now[w] else "IS WHOLE AGAIN",*new or now[w],sep="\n  ");sys.exit(0)
print(time.strftime("%T"),"nothing in the time given")
