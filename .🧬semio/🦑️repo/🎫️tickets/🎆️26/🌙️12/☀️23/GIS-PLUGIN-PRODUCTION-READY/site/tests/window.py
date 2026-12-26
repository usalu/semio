import os,sys,time,shutil,re,subprocess
base=os.path.expanduser('~/.g/target-terrain/debug/build'); go='--delete' in sys.argv
day=time.mktime(time.strptime('2026-12-25','%Y-%m-%d')); at=lambda h:day+h*3600
ps=subprocess.run(['ps','-axo','command'],capture_output=True,text=True).stdout
used=set(re.findall(r'target-terrain/debug/build/[^/ ]+/([0-9a-f]{16})',ps)); tot={}; free=0
for pkg in os.listdir(base):
    for h in os.listdir(f'{base}/{pkg}'):
        p=f'{base}/{pkg}/{h}'; s=m=0
        for a,_,fs in os.walk(p):
            for f in fs:
                st=os.lstat(os.path.join(a,f)); s+=st.st_blocks*512; m=max(m,st.st_mtime)
        k='terrain <23:44' if m<at(23.73) else 'rest 23:44-00:17' if m<at(24.29) else 'later'
        if h in used: k+=' (in use)'
        tot[k]=tot.get(k,0)+s
        if go and k=='rest 23:44-00:17': shutil.rmtree(p); free+=s
print({k:round(v/2**30,2) for k,v in tot.items()},'in use',len(used),'freed',round(free/2**30,2))
