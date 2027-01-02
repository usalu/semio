#!/usr/bin/env python3
"""🛌️ exposed-but-off.py <stage.json> < output of exposed-before-a-landing.py: may a landing go although that tool says EXPOSED? Only when each Mac it names as EXPOSED says itself, asked now (sync_off.py), that its sync is off, so that nothing arrives there, (a Mac of `must-answer.txt` never counts as off: g1-m21 since 1 January 2027, 22:31), or stands in the stage's `"exposedKnown": {"g1-m05": "whose yes and why"}`. A line about a text the stage names in `readAndJoined` by Mac and sum no longer counts (read-and-joined.py, 2 January 2027). Exit 0: only such; 1: another one, or no line to judge by.
@see still-off.py, own-texts.py"""
import json,os,re,sys
def judge(text,off,known):
    """⚖️ The Macs that sleep, those named by a yes, those that stop the landing."""
    macs=sorted(set(re.findall(r"^(?:EXPOSED|NEW FILE BY TWO)\b.*?\b(g1-m\d\d)\b",text,re.M)));asleep=[m for m in macs if off(m) is True];named=[m for m in macs if m not in asleep and len(str(known.get(m,"")))>=20]
    return asleep,named,[m for m in macs if m not in asleep and m not in named]
if __name__=="__main__":
    if sys.argv[1:]==["test"]:
        t="EXPOSED, this Mac only receives: own text replaced whole g1-m17 46dd a/b.rs\nEXPOSED x g1-m05 1 c\nown lines, joined g1-m08 2 d\n"
        assert judge(t,lambda m:m=="g1-m17",{})==(["g1-m17"],[],["g1-m05"]) and judge(t,lambda m:m=="g1-m17",{"g1-m05":"a yes with its reason named"})==(["g1-m17"],["g1-m05"],[]) and judge(t,lambda m:None,{"g1-m05":"no"})==([],[],["g1-m05","g1-m17"]) and judge("nobody",lambda m:True,{})==([],[],[]);print("all good");sys.exit()
    sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import sync_off,macs
    import importlib.util
    s=importlib.util.spec_from_file_location("r",os.path.join(os.path.dirname(os.path.abspath(__file__)),"read-and-joined.py"));r=importlib.util.module_from_spec(s);s.loader.exec_module(r)
    d=json.load(open(sys.argv[1],encoding="utf8"));known=d.get("exposedKnown",{});named=r.rows(r.whole(os.path.basename(os.path.dirname(os.path.abspath(sys.argv[1])))))[0];lines=sys.stdin.read().split("\n");free=[l for l in lines if r.covered(l,named)];a,n,bad=judge("\n".join(l for l in lines if l not in free),lambda m:False if m.removeprefix("g1-") in macs.must() else sync_off.off(m),known)
    print("exposed, but off by their own answer:",*(a or ["nobody"]),"| named by a yes:",*([f"{m} ({known[m][:90]})" for m in n] or ["nobody"]),"| read and joined:",len(free),"| STOPS:",*(bad or ["nobody"]));sys.exit(1 if bad or not a+n+free else 0)
