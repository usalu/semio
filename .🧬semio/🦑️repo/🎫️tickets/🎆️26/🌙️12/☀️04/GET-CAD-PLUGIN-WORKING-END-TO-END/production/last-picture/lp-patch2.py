import sys,subprocess,os,shutil,tempfile
base,new,out=sys.argv[1:4]; files=sys.argv[4:]
text=b''
for f in files:
    old=os.path.join(base,f); ex=os.path.exists(old)
    r=subprocess.run(['diff','-u','--label',('a/'+f) if ex else '/dev/null','--label','b/'+f,old if ex else '/dev/null',os.path.join(new,f)],capture_output=True)
    assert r.returncode in (0,1),r.stderr
    text+=r.stdout
open(out,'wb').write(text)
dry=tempfile.mkdtemp()
for f in files:
    if os.path.exists(os.path.join(base,f)):
        os.makedirs(os.path.dirname(os.path.join(dry,f)),exist_ok=True); shutil.copy(os.path.join(base,f),os.path.join(dry,f))
subprocess.run(['patch','-p1','-s','-i',os.path.abspath(out)],cwd=dry,check=True)
for f in files: assert open(os.path.join(dry,f),'rb').read()==open(os.path.join(new,f),'rb').read(),f
shutil.rmtree(dry)
print('dry run clean',out,text.count(b'\n'),'lines')
