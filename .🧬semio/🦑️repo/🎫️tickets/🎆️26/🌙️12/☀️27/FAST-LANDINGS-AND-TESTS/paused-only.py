#!/usr/bin/env python3
"""⏸️ paused-only.py [<stage.json>] < output of receivers-have.py | --test: may a landing go although machines lack what its changed files ask for? Only when each of them says itself, asked now (sync_off.py), that its sync is switched off: it then gets neither the first nor the second step and stays as it is (g1-m11 since 31 December, 22:38). Or the stage names the machine in `"receiversTried": {"m08": {"until": "2027-01-01 06:10", "why": "…"}}`: its own text was read and gives every name asked for; it holds until then, at most for two hours. Exit 0: only such machines lack something; 1: another one does, or a machine does not say. Whoever switches that sync on has to look first."""
import json,re,sys,time
R="/Users/Shared/semio-store/v1/origins/"
def unread(text):
    """🕳️ The machines receivers-have.py could not read: as good as lacking, and passed by the same answer only."""
    return [m for l in re.findall(r"^RECEIVERS: .*?not read: ([m\d, ]+)",text,re.M) for m in re.findall(r"m\d\d",l)]
def lacking(text):return sorted(set(re.findall(r"^NOT +(m\d\d) ",text,re.M))|set(unread(text)))
def paused(said,now):return said is True
def tried(row,now):
    try:u=time.mktime(time.strptime(row["until"],"%Y-%m-%d %H:%M"));return now<u<=now+7200 and len(row["why"])>=20
    except (KeyError,TypeError,ValueError):return False
def product(stage):
    """📦️ Whether a stage is product code alone, which a Mac with a long queue does not hold up: nothing below repo, the process module or the sync, and it deletes nothing (coordinating session, 2 January 2027, 06:10)."""
    b=list((stage or {}).get("bases") or []);q=lambda p:"/"+p.replace("\ufe0f","");return bool(b) and not stage.get("deletes") and not any(x in q(p) for p in b for x in("/🦑repo/","/🏃process/","/🔁replica/"))
def queue(m):
    """🐌️ How many files wait on this Mac to be laid, by its own record of the last ten minutes; 0 when it does not say."""
    try:
        a=json.load(open(R+"g1-"+m+"/attest.json",encoding="utf8"));return int((a.get("queue") or {}).get("checkout") or 0) if time.time()-a["wallMs"]/1000<600 else 0
    except(OSError,ValueError,KeyError,TypeError):return 0
def main(text,read,now,named=None,stage=None,waits=queue):
    named=named or {};slow={m:waits(m) for m in lacking(text)} if product(stage) else {}
    m=lacking(text);count=re.search(r"^RECEIVERS: (\d+) lack something",text,re.M)
    if not m or (int(count[1])!=len(set(re.findall(r"^NOT +(m\d\d) ",text,re.M))) if count else not unread(text)):print("the output does not name who lacks something");return 1
    bad=[x for x in m if not paused(read(x),now) and not tried(named.get(x),now) and slow.get(x,0)<=500];by=[x for x in m if tried(named.get(x),now)]
    for x in m:
        if slow.get(x,0)>500 and x not in by:print("PRODUCT CODE PASSES A MAC WITH A LONG QUEUE, name it in the GO: g1-"+x,"|",slow[x],"files wait there")
    for x in by:print("read there, gives what is asked for:",x,"|",named[x]["why"][:200])
    print("sync paused, gets neither step:",", ".join(x for x in m if x not in bad and x not in by and slow.get(x,0)<=500) or "nobody","| LACKS IT AND RECEIVES:" if bad else "",", ".join(bad));return 1 if bad else 0
def record(m):
    import os;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import sync_off;return sync_off.off(m)
def test():
    t="ok  m02 x\nNOT m11 queue 0 | MISSING: all\nRECEIVERS: 1 lack something\n";p=True
    assert main(t,lambda m:p,1000)==0 and main(t,lambda m:False,1000)==1 and main(t,lambda m:None,1000)==1
    assert main(t.replace("1 lack","2 lack"),lambda m:p,1000)==1 and main("RECEIVERS: not read: m11",lambda m:p,1000)==0 and main("RECEIVERS: not read: m11, m07",lambda m:m=="m11",1000)==1 and main("RECEIVERS: not read: m11",lambda m:None,1000)==1 and main("nothing",lambda m:p,1000)==1 and main("NOT m17 queue 0 | OTHER TEXT: all\nRECEIVERS: not read: m02, m08",lambda m:p,1000)==0 and main("NOT m07 queue 9 | OTHER TEXT: all\nRECEIVERS: not read: m02",lambda m:m=="m02",1000)==1 and main("NOT m17 queue 0 | OTHER TEXT: all",lambda m:p,1000)==1
    P={"bases":{"🧰️framework/🛍️products/💻️os/x.ts":None}};no=lambda m:False;long=lambda m:900 if m=="m11" else 3
    assert main(t,no,1000,None,P,long)==0 and main(t,no,1000,None,P,lambda m:500)==1 and main(t,no,1000,None,{**P,"deletes":["a"]},long)==1 and main(t.replace("1 lack","2 lack").replace("RECEIVERS","NOT m07 queue 0 | MISSING: all\nRECEIVERS"),no,1000,None,P,long)==1
    for p in("🧰️framework/🛍️products/🦑️repo/x.ts","🧰️framework/🔨️modules/🏃️process/x.ts","a/🔁️replica/x"):assert main(t,no,1000,None,{"bases":{p:None,"b":None}},long)==1
    n=time.time();w=lambda s:time.strftime("%Y-%m-%d %H:%M",time.localtime(n+s));y=lambda s,why="x"*20:{"m11":{"until":w(s),"why":why}};none=lambda m:None;assert main(t,none,n,y(3600))==0 and main(t,none,n,y(-3600))==1 and main(t,none,n,y(9000))==1 and main(t,none,n,y(3600,"no"))==1 and main(t,none,n,{"m08":y(3600)["m11"]})==1;print("passes")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else main(sys.stdin.read(),record,time.time(),json.load(open(sys.argv[1],encoding="utf8")).get("receiversTried") if len(sys.argv)==2 else None,json.load(open(sys.argv[1],encoding="utf8")) if len(sys.argv)==2 else None))
