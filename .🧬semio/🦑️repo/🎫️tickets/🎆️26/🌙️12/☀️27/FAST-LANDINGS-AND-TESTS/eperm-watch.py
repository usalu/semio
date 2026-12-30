"""🔒️ Which test runs of this machine met EPERM since a moment: per run the test files, whether `launchctl` stands near the refusal, and the line. Reads the kept run logs only. Usage: python3 -I eperm-watch.py <YYYY-MM-DD HH:MM> [<YYYY-MM-DD HH:MM>]"""
import os,re,sys,time
R='/Users/ueli/Documents/semio/.cache/f/runs/';at=lambda s:time.mktime(time.strptime(s,'%Y-%m-%d %H:%M'));a=at(sys.argv[1]);z=at(sys.argv[2]) if len(sys.argv)>2 else time.time()
HIT=re.compile(r'\bEPERM\b|[Oo]peration not permitted|sandbox_apply');runs=tests=hits=0
low=time.strftime('%Y%m%dT%H%M%S',time.gmtime(a-7200));high=time.strftime('%Y%m%dT%H%M%S',time.gmtime(z))
for d in sorted(n for n in os.listdir(R) if low<=n[:15]<=high):
    for f in [R+d+'/output.log']:
        if not os.path.isfile(f) or not a<=os.path.getmtime(f)<z:continue
        runs+=1
        with open(f,'rb') as h:
            h.seek(max(0,os.path.getsize(f)-8_000_000));L=h.read().decode('utf8','replace').split('\n')
        if not any('bun test v' in l for l in L):continue
        tests+=1;file='?'
        for i,l in enumerate(L):
            m=re.search(r'([^\s"/]*/?[^\s"]*🧪️tests/[^\s":]*\.ts)',l)
            if m:file=m[1]
            if HIT.search(l):
                hits+=1;near='launchctl near' if any('launchctl' in x for x in L[max(0,i-12):i+13]) else 'NO launchctl near';print(time.strftime('%H:%M:%S',time.localtime(os.path.getmtime(f))),d[:26],'|',near,'|',file[-110:],'|',l.strip()[:200])
print('files read',runs,'| with bun tests',tests,'| refusal lines',hits)
