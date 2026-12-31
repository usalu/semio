import sys;sys.exit("closed since 30 December, 20:40: a clone of a whole folder blocks every other write of the volume (sync of the hub ended at 20:19 and 20:23)")
"""💽️ The real space one cloned copy takes: free blocks of the volume before and after `clonefile` of one live top folder, with the drift of an equal interval without a clone beside it, then the time and space of removing it (`rm -rf`, which never follows a link). Usage: python3 -I overlay-by-clone-disk.py <top folder>..."""
import ctypes,os,subprocess,sys,time
L=os.path.expanduser('~/Documents/semio');B=os.path.expanduser('~/.l/oc-disk');c=ctypes.CDLL(None,use_errno=True)
def free():
    os.sync();time.sleep(2);s=os.statvfs(B);return s.f_bfree*s.f_frsize
os.makedirs(B,exist_ok=True)
for top in sys.argv[1:]:
    target=B+'/'+top
    a=free();time.sleep(20);b=free();t=time.time()
    if c.clonefile((L+'/'+top).encode(),target.encode(),1):raise SystemExit('clone failed %d'%ctypes.get_errno())
    cloned=time.time()-t;d=free();took=time.time()-t
    n=sum(len(x)+len(y) for _,x,y in os.walk(target))
    print(f'{top}: {n} entries, clone {cloned:.0f} s, free fell {(b-d)/2**20:.0f} MiB in {took:.0f} s (drift without a clone in 22 s: {(a-b)/2**20:.0f} MiB)',flush=True)
    a=free();t=time.time();subprocess.run(['/usr/bin/time','-l','rm','-rf',target],check=True);took=time.time()-t;d=free()
    print(f'{top}: rm -rf {took:.0f} s, free rose {(d-a)/2**20:.0f} MiB',flush=True)
os.rmdir(B)
