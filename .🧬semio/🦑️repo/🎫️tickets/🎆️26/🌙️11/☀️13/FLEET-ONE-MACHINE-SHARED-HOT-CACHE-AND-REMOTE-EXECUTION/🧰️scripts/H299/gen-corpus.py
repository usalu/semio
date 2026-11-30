"""One-off generator of the rotation corpus of H299: adds recorded cycles to part of the seeded cases and hand cases of the new rules, then copies the verdicts of the independent oracle."""
import json,subprocess,sys
D=sys.argv[1]+"/🧪️tests/"
GIB=1<<30
c=json.load(open(D+"🔣️.json"))
for i,row in enumerate(c["cases"]):
    if row["name"].startswith("seeded ") and "usedBytes" in row and i%2==0:
        used=row["usedBytes"];slack=max(0,row["allocatedBytes"]-used)
        row["reclaimedAfterBytes"]=used+slack//(1+i%4)
        row["allocatedBytes"]=max(row["allocatedBytes"],row["reclaimedAfterBytes"])
    if row["name"].startswith("seeded ") and "usedBytes" not in row and i%3==0:
        row["reclaimedAfterBytes"]=row["allocatedBytes"]//(1+i%5)
hand=[
 ("reclaim first: the 96 GiB image above the cap has no recorded cycle yet","darwin",96*GIB,47*GIB,12*GIB,None,20*GIB,24*GIB),
 ("the recorded cycle left the slack: retire by draining under pressure","darwin",96*GIB,47*GIB,12*GIB,46*GIB,20*GIB,24*GIB),
 ("the recorded cycle left the slack: rotate while the host has room","darwin",96*GIB,47*GIB,12*GIB,46*GIB,42*GIB,24*GIB),
 ("the recorded cycle returned the blocks: the residue is below a sixteenth of the capacity","darwin",96*GIB,6*GIB,1*GIB,6*GIB,20*GIB,24*GIB),
 ("residue exactly at a sixteenth of the capacity retires","darwin",96*GIB,12*GIB,6*GIB,12*GIB,42*GIB,24*GIB),
 ("residue one byte below a sixteenth of the capacity is kept","darwin",96*GIB,12*GIB,6*GIB+1,12*GIB,42*GIB,24*GIB),
 ("a detached image allocated to 90 percent of its capacity is due","darwin",40*GIB,36*GIB,None,None,50*GIB,24*GIB),
 ("a detached image allocated to 90 percent less a byte is kept","darwin",40*GIB,36*GIB-1,None,None,50*GIB,24*GIB),
 ("a detached image that its cycle left full of data is not due again","darwin",40*GIB,38*GIB,None,37*GIB,50*GIB,24*GIB),
 ("a detached image whose cycle returned its blocks may be due again once it fills","darwin",40*GIB,38*GIB,None,3*GIB,50*GIB,24*GIB),
 ("a detached image above the cap is reclaimed, never retired","darwin",96*GIB,96*GIB,None,None,1*GIB,24*GIB),
 ("a mounted image within the cap is kicked, not cycled","darwin",32*GIB,30*GIB,10*GIB,None,5*GIB,24*GIB),
 ("a detached linux image is reclaimed as well","linux",100*GIB,95*GIB,None,None,50*GIB,24*GIB),
 ("a platform without images keeps a full detached image","freebsd",40*GIB,40*GIB,None,None,50*GIB,24*GIB),
]
for name,plat,cap,alloc,used,after,free,res in reversed(hand):
    row={"name":name,"platform":plat,"capacityBytes":cap,"allocatedBytes":alloc,"hostFreeBytes":free,"hostReserveBytes":res,"verdict":"keep"}
    if used is not None:row["usedBytes"]=used
    if after is not None:row["reclaimedAfterBytes"]=after
    c["cases"].insert(5,row)
json.dump(c,open(D+"🔣️.json","w"),indent=1,ensure_ascii=False)
out=json.loads(subprocess.check_output([sys.executable,D+"🐍️.py",D+"🔣️.json"]))
for row,v in zip(c["cases"],out["verdicts"]):row["verdict"]=v
json.dump(c,open(D+"🔣️.json","w"),indent=1,ensure_ascii=False)
print({v:out["verdicts"].count(v) for v in set(out["verdicts"])})
print([ (r["name"][:40],r["verdict"]) for r in c["cases"][5:19]])
