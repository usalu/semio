import json,subprocess,os,time,sys
ROOT="/Users/ueli/Documents/semio"
d=json.load(open('rev-xref.json'))
def hobj(fp): return subprocess.run(["git","hash-object",fp],cwd=ROOT,capture_output=True).stdout.decode().strip()
done=[];amb=[]
for x in d:
    fp=os.path.join(ROOT,x['p'])
    ok=x['nB_ref']>0 and x['nA_ref']==0 and x['B'] is not None
    if not ok:
        why=[]
        if x['nB_ref']==0: why.append("no B-only symbol referenced elsewhere (%d B-only tokens)"%len(x['onlyB']))
        if x['nA_ref']>0: why.append("A-only symbols still referenced elsewhere: "+",".join(x['A_ref_elsewhere'][:6]))
        amb.append(dict(x,why="; ".join(why)));continue
    if not os.path.isfile(fp) or hobj(fp)!=x['A']:
        amb.append(dict(x,why="working file changed since scan"));continue
    data=subprocess.run(["git","cat-file","blob",x['B']],cwd=ROOT,capture_output=True).stdout
    tmp=os.path.join(os.path.dirname(fp),".rev-restore.tmp")
    open(tmp,"wb").write(data)
    if hobj(fp)!=x['A']:
        os.remove(tmp);amb.append(dict(x,why="changed at write time"));continue
    os.chmod(tmp,os.stat(fp).st_mode&0o7777)
    os.replace(tmp,fp)
    done.append(x)
json.dump({"restored":[(x['p'],x['A'],x['B'],x['commit']) for x in done],"ambiguous":[(a['p'],a['A'],a['B'],a['commit'],a['why']) for a in amb]},open('rev-restore-log.json','w'),ensure_ascii=False,indent=1)
print(len(done),len(amb))
