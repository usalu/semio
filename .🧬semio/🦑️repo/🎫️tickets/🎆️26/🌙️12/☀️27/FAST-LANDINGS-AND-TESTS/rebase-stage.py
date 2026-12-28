"""🔁️ Three-way rebase of the files of a stage that moved: onto the tree of the stages ahead, else onto live. usage: python3 -I rebase-stage.py <stage> [<ahead>...]; writes only when every file merges cleanly."""
import hashlib,json,os,shutil,subprocess,sys,tempfile
R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');S=H+sys.argv[1]+'/';ahead=sys.argv[2:]
d=json.load(open(S+'stage.json'));read=lambda p:open(p,'rb').read();sha=lambda data:hashlib.sha256(data).hexdigest();plan={}
for path,base in d['bases'].items():
    if base is None:continue
    now=R+path
    for name in ahead:
        if os.path.exists(H+name+'/tree/'+path):now=H+name+'/tree/'+path
    theirs=read(now)
    if sha(theirs)==base:continue
    with tempfile.TemporaryDirectory() as temporary:
        for name,data in (('ours',read(S+'tree/'+path)),('base',read(S+'base/'+base)),('theirs',theirs)):open(temporary+'/'+name,'wb').write(data)
        merged=subprocess.run(['git','merge-file','-p',temporary+'/ours',temporary+'/base',temporary+'/theirs'],capture_output=True)
    print('conflicts %d'%merged.returncode if merged.returncode else 'clean','|',path.split('modules/')[-1])
    plan[path]=(theirs,merged.stdout,merged.returncode)
if any(code for *_,code in plan.values()):sys.exit('nothing written / nichts geschrieben')
if plan:
    backup=S.rstrip('/')+'.before-rebase'
    if not os.path.exists(backup):shutil.copytree(S,backup)
    for path,(theirs,merged,_) in plan.items():
        d['bases'][path]=sha(theirs);open(S+'base/'+sha(theirs),'wb').write(theirs);open(S+'tree/'+path,'wb').write(merged)
    json.dump(d,open(S+'stage.json','w'),ensure_ascii=False,indent=2)
print(len(plan),'rebased')
