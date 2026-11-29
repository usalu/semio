"""H218: rebase a stage on the live tree. usage: rebase.py <src-stage> <dst-stage> <lane> <title>. Copies the stage, three-way merges every moved base (git merge-file, file level only), stores the live bytes as the new base, lists conflicts."""
import hashlib,json,os,shutil,subprocess,sys
R='/Users/ueli/Documents/semio';src,dst,lane,title=sys.argv[1:5]
shutil.rmtree(dst,ignore_errors=True);shutil.copytree(src,dst,symlinks=True)
st=json.load(open(dst+'/stage.json'));sha=lambda b:hashlib.sha256(b).hexdigest()
w=os.path.join(os.path.dirname(dst),'w-'+os.path.basename(dst));os.makedirs(w,exist_ok=True)
for rel,h in list(st['bases'].items()):
    lp=f'{R}/{rel}'
    if not os.path.exists(lp): print('LIVE GONE',rel);continue
    live=open(lp,'rb').read();lh=sha(live)
    if lh==h: continue
    base=open(f'{dst}/base/{h}','rb').read();tp=f'{dst}/tree/{rel}';mine=open(tp,'rb').read()
    if mine==base: shutil.copyfile(lp,tp);print('stage had no edit, took live',rel[-60:])
    else:
        for n,d in (('b',base),('l',live),('s',mine)): open(f'{w}/{n}','wb').write(d)
        r=subprocess.run(['git','merge-file','-p',f'{w}/s',f'{w}/b',f'{w}/l'],capture_output=True)
        open(tp,'wb').write(r.stdout);print('merged' if r.returncode==0 else 'CONFLICTS %d'%r.returncode,rel[-70:])
    open(f'{dst}/base/{lh}','wb').write(live);st['bases'][rel]=lh
st['lane']=lane;st['title']=title;st['id']=os.path.basename(dst)
json.dump(st,open(dst+'/stage.json','w'),ensure_ascii=False,indent=1)
