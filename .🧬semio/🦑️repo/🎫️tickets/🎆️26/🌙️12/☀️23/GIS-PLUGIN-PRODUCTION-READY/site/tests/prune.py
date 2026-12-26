import os,sys,shutil,time
root=os.path.expanduser(sys.argv[1]); assert '/.g/target-' in root; since=time.time()-float(sys.argv[2])*60; freed=n=0
for prof in ('wasm32-wasip2/release/build','release/build','debug/build'):
    base=os.path.join(root,prof)
    if not os.path.isdir(base): continue
    for pkg in os.listdir(base):
        d=os.path.join(base,pkg)
        if not os.path.isdir(d): continue
        info=[]
        for h in os.listdir(d):
            p=os.path.join(d,h); size=0; new=0; kinds=set()
            for a,_,fs in os.walk(p):
                for f in fs:
                    s=os.lstat(os.path.join(a,f)); size+=s.st_blocks*512; new=max(new,s.st_mtime); kinds.add(f.rsplit('.',1)[-1] if '.' in f else 'bin')
            info.append((new,size,p,'rlib' in kinds or 'rmeta' in kinds))
        libs=sorted((i for i in info if i[3]),reverse=True)
        if libs and libs[0][0]>=since:
            for i in libs[1:]:
                if i[0]<since: shutil.rmtree(i[2]); freed+=i[1]; n+=1
print(root,n,'old generations',round(freed/2**30,2),'GB')
