import json,sys,hashlib,os,subprocess,shutil
R='/Users/ueli/Documents/semio/'
S=sys.argv[1]; apply=len(sys.argv)>2 and sys.argv[2]=='apply'
j=json.load(open(S+'/stage.json'))
out={}
for p,b in j['bases'].items():
    lp=R+p
    live=open(lp,'rb').read() if os.path.exists(lp) else None
    lh=hashlib.sha256(live).hexdigest() if live is not None else None
    if lh==b: continue
    tp=S+'/tree/'+p
    if b is None or live is None:
        print('SPECIAL',p[-80:],b,lh);continue
    bp=S+'/base/'+b
    if not os.path.exists(bp): print('NOBASE',p[-80:]);continue
    if not os.path.exists(tp): print('NOTREE',p[-80:]);continue
    if open(tp,'rb').read()==live: print('LIVE==TREE',p[-80:]);continue
    if open(tp,'rb').read()==open(bp,'rb').read(): print('TREE==BASE (no change)',p[-80:]);continue
    r=subprocess.run(['git','merge-file','-p','-L','stage','-L','base','-L','live',tp,bp,R+p],capture_output=True)
    print('conflicts',r.returncode,p[-80:])
    open('/tmp/_unused','w') if False else None
    wp=os.path.join(os.getcwd(),'m-'+hashlib.sha256(p.encode()).hexdigest()[:10])
    open(wp,'wb').write(r.stdout)
    out[p]=wp
    print('  ->',wp)
json.dump(out,open('merged.json','w'),ensure_ascii=False,indent=1)
