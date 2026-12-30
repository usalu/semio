"""🧪️ mesh_ask.py against a pretended machine: rest is asked again, a silent machine and an endless rest raise, a damaged answer is asked again. Usage: python3 -I mesh-ask-test.py"""
import json,os
ns={};exec(open(os.path.expanduser("~/.local/share/semio/mesh_ask.py")).read(),ns);ask,Incomplete=ns["ask"],ns["Incomplete"];P=[f"f{i}" for i in range(500)];calls=[]
def short(part):calls.append(len(part));return {"rows":[{"path":p} for p in part[:7]],"rest":part[7:]}
assert [len(ask("m20","read",P,runner=short)),len(calls)]==[500,72]
def silent(part):raise ValueError
def nothing(part):return {"rows":[],"rest":part}
for bad in(silent,nothing):
    try:ask("m20","read",P,runner=bad);raise SystemExit("did not fail")
    except Incomplete as e:assert "500 of 500" in str(e)
    rows,left=ask("m20","read",P,runner=bad,partly=True);assert (rows,len(left))==([],500)
turn=[0]
def flaky(part):
    turn[0]+=1
    if turn[0]%2:raise ValueError
    return {"rows":[{"path":p} for p in part]}
assert len(ask("m20","read",P,runner=flaky))==500
def lost(part):return {"rows":[{"path":p} for p in part if p!="f3"]}
try:ask("m20","read",P,runner=lost);raise SystemExit("did not fail")
except Incomplete as e:assert "1 of 500" in str(e)
print("5 cases pass")
