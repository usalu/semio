import os,re
Q='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H403/queue.txt'
log='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🗑️generated/H403/train.log'
txt=open(log,encoding='utf8').read().split('\n')
running=[l for l in txt if ' START ' in l]
print('last START:',running[-1][:60])
mine=['/1203/TY1/final','/1203/S1/stage','/1203/SR2/stage','/1201/R6/H440']
assert not any(any(m in l for m in mine) for l in running[-3:]),'in flight'
ren={'TY1b':'TY1c','S1':'S1b','SR2d':'SR2e','H440f':'H440g'}
lines=open(Q,encoding='utf8').read().split('\n')
trail=lines[-1]==''
if trail: lines=lines[:-1]
assert not any(l.split(' ')[0] in ren.values() for l in lines),'already queued'
out=[];changed=[]
for l in lines:
    p=l.split(' ')
    if len(p)>=3:
        a=p[2].split(',');b=[ren.get(x,x) for x in a]
        if a!=b: p[2]=','.join(b);changed.append(p[0]);l=' '.join(p)
    out.append(l)
new=['TY1c /Users/ueli/semio-wave-sp/1203/TY1/final U1c,U3f','S1b /Users/ueli/semio-wave-sp/1203/S1/stage LP1b','SR2e /Users/ueli/semio-wave-sp/1203/SR2/stage LP1b','H440g /Users/ueli/semio-wave-sp/1201/R6/H440 LP1b']
i=[k for k,l in enumerate(out) if l.startswith('US1')]
assert i,'no US1 line'
at=i[0]+1
out[at:at]=new
tmp=Q+'.rs13tmp';open(tmp,'w',encoding='utf8').write('\n'.join(out)+('\n' if trail else ''));os.replace(tmp,Q)
print('changed afters:',changed);print('inserted after line',at)
