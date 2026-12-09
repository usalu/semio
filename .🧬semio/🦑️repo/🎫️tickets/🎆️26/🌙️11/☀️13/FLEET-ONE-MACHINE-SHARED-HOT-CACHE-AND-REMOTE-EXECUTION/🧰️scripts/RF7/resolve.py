"""🩹 usage: resolve.py STAGE QUEUE ID: takes the conflict file of STAGE-conflicts (single hunk), uses the replacement from replace_file (stdin JSON {"hunk": 0, "text": ...}) is not supported; this one resolves the FX2b scheduler hunk by taking the tip line and adding the stage's pinsPath"""
import os,sys,json,hashlib,subprocess,tempfile
st,q,sid=sys.argv[1:4]
here=os.path.dirname(os.path.abspath(__file__))
c=[os.path.join(r,f) for r,_,fs in os.walk(st+'-conflicts') for f in fs][0]
p=os.path.relpath(c,st+'-conflicts')
t=open(c,encoding='utf8').read()
a,rest=t.split("<<<<<<< stage\n",1);hs,rest=rest.split("=======\n",1);ht,rest=rest.split(">>>>>>> tip\n",1)
add=',pinsPath=join(dirname(journalPath),"build-scheduler.refusals.json")'
assert ht.rstrip('\n').endswith('"build-scheduler.operations.json");') and add in hs
new=ht.rstrip('\n')[:-1]+add+';\n'
out=(a+new+rest).encode()
tmp=tempfile.mkdtemp();r=subprocess.run(['python3',os.path.join(here,'..','precheck','conflicts.py'),os.path.abspath(q),'400',os.path.join(here,'..','..','🗑️generated','H403','train.log'),'--tip',sid,p,'--out',tmp],capture_output=True,text=True)
bm=json.load(open(tmp+'/bases.json'));tip=open(tmp+'/'+p,'rb').read();h=bm[p]
def put(x,b):
    os.makedirs(os.path.dirname(x),exist_ok=True);open(x+'.tmp','wb').write(b);os.replace(x+'.tmp',x)
put(st+'/tree/'+p,out);put(st+'/base/'+h,tip)
s=json.load(open(st+'/stage.json'));s['bases'][p]=h;put(st+'/stage.json',json.dumps(s,ensure_ascii=False,indent=1).encode())
import shutil;shutil.rmtree(st+'-conflicts');print('resolved',p.split('build/')[-1],h[:8])
