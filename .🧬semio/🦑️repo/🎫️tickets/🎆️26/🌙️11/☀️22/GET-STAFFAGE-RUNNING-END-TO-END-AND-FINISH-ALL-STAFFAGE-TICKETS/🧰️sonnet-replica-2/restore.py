import json,sys,os,shutil,hashlib
R="/Users/ueli/Documents/semio"
res=json.load(open(sys.argv[1])); done=[];skip=[]
def sha(p): return hashlib.sha256(open(p,'rb').read()).hexdigest()
for x in res:
    if not x['kind'].endswith('RESTORE'): continue
    live=R+"/"+x['rel']
    if not os.path.isfile(live) or sha(live)!=x['headsha'] or sha(x['lost'])!=x['lostsha']: skip.append(x['rel']); continue
    tmp=live+".restore-tmp"; shutil.copy2(x['lost'],tmp)
    if sha(live)!=x['headsha']: os.remove(tmp); skip.append(x['rel']); continue
    os.rename(tmp,live); done.append(x['rel'])
json.dump({"restored":done,"skipped":skip},open(sys.argv[2],"w"),ensure_ascii=False,indent=0)
print(len(done),len(skip),skip)
