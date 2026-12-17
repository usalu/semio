import json,os,sys
ROOT='/Users/ueli/Documents/semio'
mode=sys.argv[1] if len(sys.argv)>1 else ''
if mode not in('apply','revert'): raise SystemExit('usage: apply.py apply|revert')
pairs=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'pairs.json'),encoding='utf-8'))
src,dst=('old','new') if mode=='apply' else ('new','old')
done=0
for row in pairs:
    p=os.path.join(ROOT,row['file']); t=open(p,encoding='utf-8').read()
    if t.count(row[src])!=1: print('SKIP',row['file'][-70:],'found',t.count(row[src])); continue
    open(p,'w',encoding='utf-8').write(t.replace(row[src],row[dst],1)); done+=1
print(mode,done,'of',len(pairs))
