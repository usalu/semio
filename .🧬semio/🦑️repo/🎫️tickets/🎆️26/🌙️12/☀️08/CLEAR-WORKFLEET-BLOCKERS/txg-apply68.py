import json,os,sys
R='/Users/ueli/Documents/semio';here=os.path.dirname(os.path.abspath(__file__))
P=json.load(open(os.path.join(here,'liv-drafts/rust-fallback/pairs.json'),encoding='utf-8'))
mode=sys.argv[1]
s,d=('old','new') if mode=='apply' else ('new','old')
for i in (6,8):
    p=os.path.join(R,P[i]['file']);t=open(p,encoding='utf-8').read()
    if t.count(P[i][s])!=1: print('SKIP',i,t.count(P[i][s])); continue
    open(p,'w',encoding='utf-8').write(t.replace(P[i][s],P[i][d],1)); print(mode,i)
