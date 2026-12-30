"""📦 Packs my own finished listings (`walk-whole.json` below the save folder, older than two hours) with gzip: writes, unpacks again, compares checksums, only then removes the original; keeps the time stamp. Usage: pack-listings.py"""
import glob,gzip,hashlib,os,time
B=G=n=0
for f in sorted(glob.glob(os.path.expanduser('~/.local/share/semio/*/walk-whole.json')),key=os.path.getsize,reverse=True):
    s=os.stat(f)
    if time.time()-s.st_mtime<7200 or os.path.islink(f): print('left',f);continue
    a=hashlib.sha256();b=hashlib.sha256();z=f+'.gz'
    with open(f,'rb') as i,gzip.open(z+'.part','wb',compresslevel=5) as o:
        while c:=i.read(1<<20): a.update(c);o.write(c)
    with gzip.open(z+'.part','rb') as i:
        while c:=i.read(1<<20): b.update(c)
    if a.digest()!=b.digest() or os.path.getsize(f)!=s.st_size: print('NOT EQUAL, kept',f);os.remove(z+'.part');continue
    os.replace(z+'.part',z);os.utime(z,(s.st_atime,s.st_mtime));B+=s.st_size;G+=os.path.getsize(z);os.remove(f);n+=1
v=os.statvfs('/Users/Shared');print(time.strftime('%T'),n,'packed and checked:',round(B/2**20),'MiB ->',round(G/2**20),'MiB; free now',round(v.f_bavail*v.f_frsize/2**20),'MiB')
