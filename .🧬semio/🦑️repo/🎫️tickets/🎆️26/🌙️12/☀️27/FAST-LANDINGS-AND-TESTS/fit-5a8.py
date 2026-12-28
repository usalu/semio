"""🧩️ Fits the 5a8 stage onto a live tree that already has round-record: for files of both stages the tree becomes the merged content of round-record-5a8-stage and the base becomes round-record-stage's content. Usage: python3 -I fit-5a8.py <source stage folder> [new stage folder] (without a target: shows only)."""
import hashlib,json,os,shutil,subprocess,sys
S=os.path.expanduser('~/.local/share/semio/');A=S+'round-record-stage/';M=S+'round-record-5a8-stage/';F=sys.argv[1].rstrip('/')+'/'
rd=lambda p:open(p,'rb').read();sha=lambda b:hashlib.sha256(b).hexdigest();js=lambda p:json.loads(rd(p+'stage.json'))
a,m,f=js(A),js(M),js(F);both=sorted(set(a['bases'])&(set(f['bases'])|set(f.get('deletes',[]))))
for p in both:
    assert p not in f.get('deletes',[]) and f['bases'][p]==a['bases'][p],('base of 5a8 is not the live content round-record was built on',p)
    assert m['bases'][p]==sha(rd(F+'tree/'+p)),('round-record-5a8-stage was merged on another 5a8 content',p)
    print('merged file:',p.split('📚️library/')[-1])
for p in set(a['bases'])-set(both): assert rd(A+'tree/'+p)==rd(M+'tree/'+p),('the two versions differ outside the shared files',p)
print(len(both),'shared,',len(a['bases'])-len(both),'only round-record, equal in both versions')
if len(sys.argv)>2:
    T=sys.argv[2].rstrip('/')+'/';assert not os.path.exists(T)
    subprocess.run(['cp','-Rc',F,T],check=True)
    for p in both:
        b=rd(A+'tree/'+p);open(T+'base/'+sha(b),'wb').write(b);shutil.copyfile(M+'tree/'+p,T+'tree/'+p);f['bases'][p]=sha(b)
    f['id']=os.path.basename(T[:-1]);json.dump(f,open(T+'stage.json','w'),ensure_ascii=False,indent=2);print('written',T,'files',len(f['bases']))
