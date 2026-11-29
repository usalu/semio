"""H242: waves and fixed time of a read of 5093 stale owners, old rule against new rule, from the numbers of the read of 11/29 (fixed time per wave 180 s: setup 100 + tail 61 + release/yield 19; time per re-inferred owner 4.6 s, 60 % re-inferred, a farm of 1, 2 and 4 children at the same per-owner time divided by the width). usage: simulate.py"""
BASE,MAX,GROW,GROWI,BUDGET=48,960,4,2,900000
def old(size,elapsed,inferred):
    if inferred*4>size: return BASE
    return max(BASE,min(MAX,size*GROW if inferred==0 else size,size*BUDGET//max(1,elapsed)))
def new(size,elapsed,inferred,variable):
    elapsed=max(1,elapsed); variable=min(elapsed,max(1,variable)); room=BUDGET-(elapsed-variable)
    fit=BASE if room<=0 else size*room//variable
    return max(BASE,min(MAX,size*(GROW if inferred*4<=size else GROWI),fit))
def run(rule,owners,fixed,per,share,width):
    left,size,waves,total=owners,BASE,0,0
    while left>0:
        n=min(size,left); infer=int(n*share); var=int(infer*per/width*1000)+int((n-infer)*0.3*1000)
        elapsed=fixed*1000+var; total+=elapsed; waves+=1; left-=n
        size=old(n,elapsed,infer) if rule=="old" else new(n,elapsed,infer,var)
    return waves,total/3600000
print("owners 5093, fixed 180 s per wave, 4.6 s per re-inferred owner, 60 % re-inferred")
print("width | old: waves, hours (fixed part) | new: waves, hours (fixed part)")
for width in (1,2,4,8):
    wo,ho=run("old",5093,180,4.6,0.6,width); wn,hn=run("new",5093,180,4.6,0.6,width)
    print(width,"|",wo,round(ho,2),"(%.2f)"%(wo*180/3600),"|",wn,round(hn,2),"(%.2f)"%(wn*180/3600))
