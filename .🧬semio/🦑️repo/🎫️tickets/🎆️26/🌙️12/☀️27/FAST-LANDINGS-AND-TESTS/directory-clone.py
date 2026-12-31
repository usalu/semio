import sys;sys.exit("closed since 30 December, 20:40: a clone of a whole folder blocks every other write of the volume (sync of the hub ended at 20:19 and 20:23)")
import os,ctypes,time,shutil,subprocess
lib=ctypes.CDLL(None,use_errno=True);o=os.path.realpath(os.path.expanduser('~/.l/3f08/warm-1'));T=os.path.realpath(os.path.expanduser('~/.l'))+'/fl-clone';shutil.rmtree(T,ignore_errors=True);os.makedirs(T)
s=o+'/🧰️framework/🔨️modules/🏃️process';n=sum(len(f) for _,_,f in os.walk(s));d=sum(1 for _ in os.walk(s));print('files',n,'folders',d,'load',os.getloadavg()[0])
for i in range(2):
    t=time.time();r=lib.clonefile(s.encode(),f'{T}/a{i}'.encode(),0);print('clonefile(folder)',r,round(time.time()-t,2),'s')
    t=time.time();subprocess.run(['cp','-cR',s,f'{T}/b{i}']);print('cp -cR',round(time.time()-t,2),'s')
a=sum(len(f) for _,_,f in os.walk(T+'/a0'));print('same count',a==n)
p=next(os.path.join(x,f[0]) for x,_,f in os.walk(T+'/a0') if f);q=p.replace(T+'/a0',s);print('mtime kept',os.stat(p).st_mtime_ns==os.stat(q).st_mtime_ns)
t=time.time();shutil.rmtree(T);print('remove 4 copies',round(time.time()-t,1),'s')
