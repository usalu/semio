import json,glob,os,hashlib,shutil,sys
apply=len(sys.argv)>1 and sys.argv[1]=="apply";ORIGIN=sys.argv[2] if len(sys.argv)>2 else 'g1-m12'
W='/Users/ueli/Documents/semio/'
L=W+'.cache/f/lost/'
ev={};anysha={};hist={}
import re
for f in glob.glob('/Users/Shared/semio-store/v1/origins/'+ORIGIN+'/segments/*.jsonl'):
    for l in open(f,errors='replace'):
        try:e=json.loads(l)
        except:continue
        ev[(e['hlc'],e['path'])]=e
        if e.get('sha256'):anysha.setdefault(e['path'],set()).add(e['sha256'])
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    for l in open(f,errors='replace'):
        try:e=json.loads(l)
        except:continue
        if e.get('sha256'):hist.setdefault(e['path'],[]).append((e['hlc'],e['sha256']))
out=[]
for d in sorted(os.listdir(L),reverse=True):
    if not d.endswith('-'+ORIGIN):continue
    for r,_,fs in os.walk(L+d):
        for x in fs:
            lp=os.path.join(r,x);rel=lp[len(L+d)+1:]
            e=ev.get((d,rel));disk=W+rel
            lsha=hashlib.sha256(open(lp,'rb').read()).hexdigest()
            if e is None:out.append(('left','no-m12-event',rel,d));continue
            if not os.path.exists(disk):out.append(('left','disk-missing',rel,d));continue
            dsha=hashlib.sha256(open(disk,'rb').read()).hexdigest()
            if dsha==lsha:out.append(('left','already-restored-or-same',rel,d));continue
            if ORIGIN!='g1-m12' and not any(h<d and s==dsha for h,s in hist.get(rel,())):out.append(('left','content-not-an-older-version(unique, kept)',rel,d));continue
            if dsha not in anysha.get(rel,()):out.append(('left','disk-is-not-an-m12-put(changed-since)',rel,d));continue
            if dsha==lsha:out.append(('left','same-content',rel,d));continue
            if apply:
                t=disk+'.sw-restore';shutil.copy2(lp,t);os.replace(t,disk)
            out.append(('restored' if apply else 'would-restore','',rel,d))
import collections
print(collections.Counter((a,b) for a,b,_,_ in out))
json.dump(out,open('🗑️generated/sw/lost-restore-'+ORIGIN+'-'+('apply' if apply else 'dry')+'.json','w'),ensure_ascii=False)
for a,b,r,d in out:
    if a!='left':print(a,d,r[-110:])
