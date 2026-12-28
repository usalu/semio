"""🧪️ Laws of `taken-back.py` on invented stages: an old text over the right base is asked about; an addition, an intended change elsewhere, a deleted and a new file are not."""
import hashlib,json,os,shutil,subprocess,sys,tempfile
D=tempfile.mkdtemp();A='one\nalpha beta\nthree\n';B='one\nalpha momentary beta\nthree\n';P='a/b.ts'
def put(f,t):os.makedirs(os.path.dirname(f),exist_ok=True);open(f,'w').write(t)
def stage(name,tree,base=B,deletes=()):
    h=None if base is None else hashlib.sha256(base.encode()).hexdigest()
    put(f'{D}/{name}/stage.json',json.dumps({'bases':{P:h},'deletes':list(deletes)}))
    if h:put(f'{D}/{name}/base/{h}',base)
    if tree is not None:put(f'{D}/{name}/tree/{P}',tree)
put(f'{D}/landed-rollback-2026-12-27/{P}',A)
try:
    for name,args,want in [('old text',(A,),1),('old text and an own line',(A+'four\n',),1),('only an addition',(B+'four\n',),0),('another line changed',(B.replace('three','drei'),),0),('deleted',(None,B,(P,)),0),('new file',(A,None),0)]:
        stage('s',*args);r=subprocess.run([sys.executable,'-I',os.path.join(os.path.dirname(os.path.abspath(__file__)),'taken-back.py'),'s'],env={**os.environ,'TAKEN_BACK_STAGES':D,'TAKEN_BACK_LIVE':D+'/live'},capture_output=True,text=True)
        assert r.returncode==want,(name,r.stdout,r.stderr);assert want==0 or 'momentary' in r.stdout;print('ok',name);shutil.rmtree(D+'/s')
    go=lambda *s:subprocess.run([sys.executable,'-I',os.path.join(os.path.dirname(os.path.abspath(__file__)),'taken-back.py'),*s],env={**os.environ,'TAKEN_BACK_STAGES':D,'TAKEN_BACK_LIVE':D+'/live'},capture_output=True,text=True)
    stage('s',A);shutil.rmtree(D+'/s/base');put(f'{D}/live/{P}',B);assert go('s').returncode==1;print('ok no base folder, live is the base')
    put(f'{D}/live/{P}',B+'moved\n');r=go('s');assert r.returncode==2 and 'BASE NOT FOUND' in r.stdout;print('ok live moved: said, not passed over')
    stage('below',B);assert go('below','s').returncode==1;print('ok the stage before it is the base')
    r=subprocess.run([sys.executable,'-I',os.path.join(os.path.dirname(os.path.abspath(__file__)),'taken-back.py'),'none'],env={**os.environ,'TAKEN_BACK_STAGES':D,'TAKEN_BACK_LIVE':D+'/live'},capture_output=True,text=True);assert r.returncode==2;print('ok a missing stage is said')
finally:shutil.rmtree(D)
