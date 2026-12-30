"""Store finished, unopened files of my own compiler lane with transparent APFS compression; bytes, size and times stay the same."""
import os,subprocess,hashlib,sys,shutil
L=sys.argv[1]; floor=int(sys.argv[2]); limit=int(sys.argv[3])
free=lambda: shutil.disk_usage(L).free//1048576
pid=[p for p in subprocess.run(['pgrep','-f','crate-name semio_hub_architect_component'],capture_output=True,text=True).stdout.split()]
opened=set(l[1:] for l in subprocess.run(['lsof','-w','-Fn','+D',L],capture_output=True,text=True).stdout.splitlines() if l.startswith('n'))
print('open files in lane',len(opened),'free',free())
groups={}
for d,ds,fs in os.walk(L):
    if d==L: ds[:]=[x for x in ds if x!='z']
    for f in fs:
        p=os.path.join(d,f); s=os.lstat(p)
        if s.st_size>int(os.environ.get("SQUEEZE_MINIMUM","1500000")) and not (s.st_flags&0x20) and f.endswith(('.rlib','.dylib','.rmeta','.o')): groups.setdefault(s.st_ino,(s,[]))[1].append(p)
sha=lambda p: hashlib.sha256(open(p,'rb').read()).hexdigest()
done=saved=0
for ino,(s,ps) in sorted(groups.items(),key=lambda x:-x[1][0].st_size):
    if any(p in opened for p in ps) or s.st_nlink!=len(ps) or s.st_size>limit*1048576: continue
    if free()<floor: print('stop at',free()); break
    t=ps[0]+'.squeeze'
    r=subprocess.run(['ditto','--noclone','--hfsCompression',ps[0],t],capture_output=True,text=True)
    if r.returncode: print('ditto',r.stderr[-200:],ps[0][-70:]); os.path.exists(t) and os.remove(t); continue
    n=os.stat(t)
    if n.st_size!=s.st_size or n.st_mtime_ns!=s.st_mtime_ns or n.st_mode!=s.st_mode or sha(t)!=sha(ps[0]): print('differs, kept',ps[0][-60:],n.st_size==s.st_size,n.st_mtime_ns-s.st_mtime_ns,n.st_mode==s.st_mode); os.remove(t); break
    if n.st_blocks>=s.st_blocks*0.9: os.remove(t); continue
    os.replace(t,ps[0])
    for q in ps[1:]: os.link(ps[0],t); os.replace(t,q)
    done+=1; saved+=(s.st_blocks-n.st_blocks)*512
    if len(sys.argv)>4 and done>=int(sys.argv[4]): break
print(done,'files, saved',saved//1048576,'MB, free',free())
