#!/usr/bin/env python3
"""🛌️ exposed-but-off.py <stage.json> < output of exposed-before-a-landing.py: may a landing go although that tool says EXPOSED? Only when each Mac it names as EXPOSED says itself, asked now (sync_off.py), that its sync is off, so that nothing arrives there, or stands in the stage's `"exposedKnown": {"g1-m05": "whose yes and why"}`. Exit 0: only such; 1: another one, or no line to judge by.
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
    sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import sync_off
    known=json.load(open(sys.argv[1],encoding="utf8")).get("exposedKnown",{});a,n,bad=judge(sys.stdin.read(),sync_off.off,known)
    print("exposed, but off by their own answer:",*(a or ["nobody"]),"| named by a yes:",*([f"{m} ({known[m][:90]})" for m in n] or ["nobody"]),"| STOPS:",*(bad or ["nobody"]));sys.exit(1 if bad or not a+n else 0)
