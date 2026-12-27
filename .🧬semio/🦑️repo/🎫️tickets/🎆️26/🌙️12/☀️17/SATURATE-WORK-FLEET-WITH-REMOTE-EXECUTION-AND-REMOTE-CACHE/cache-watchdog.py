"""🐕️ Watches the load profiles of the shared cache server; when three in a row refuse over 90 % of at least 500 requests it saves the log and a process sample and ends the server with SIGTERM, so its supervisor starts it again, at most once in 20 minutes. Ends by itself after 24 hours or when `cache-watchdog.stop` exists beside its log. A stopgap until cache-memory is live and proven."""
import os,re,subprocess,sys,time
G=os.path.dirname(os.path.abspath(__file__))+'/🗑️generated/day-1226/cache-wedge';os.makedirs(G,exist_ok=True);F='/Users/ueli/Documents/semio/.cache/f/sidecars/build-cache.log';note=lambda t:open(G+'/watchdog.log','a').write(time.strftime('%d. %H:%M:%S ')+t+'\n')
run=lambda *a:subprocess.run(a,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True).stdout
end=time.time()+86400;last='';bad=0;done=0.0;note('started')
while time.time()<end and not os.path.exists(G+'/cache-watchdog.stop'):
    with open(F,'rb') as h: h.seek(max(0,os.path.getsize(F)-400000));L=[l for l in h.read().decode('utf8','replace').split('\n') if 'load profile of' in l]
    if L and L[-1][:19]!=last:
        l=L[-1];last=l[:19];q=int(re.search(r'(\d+) request\(s\)',l)[1]);m=re.search(r'refused (\d+)',l);r=int(m[1]) if m else 0;bad=bad+1 if q>=500 and r>0.9*q else 0
        if bad>=3 and time.time()-done>1200:
            p=run('/usr/sbin/lsof','-nP','-iTCP:6094','-sTCP:LISTEN','-t').split();s=time.strftime('%H%M%S');note(f'JAM {last} requests {q} refused {r}, server {p}')
            if len(p)==1 and 'bun' in run('/bin/ps','-p',p[0],'-o','command='):
                run('/usr/bin/sample',p[0],'3','-file',f'{G}/sample-{s}.txt');open(f'{G}/log-{s}.txt','w').write('\n'.join(open(F,errors='replace').read().split('\n')[-3000:]));os.kill(int(p[0]),15);done=time.time();bad=0;note('ended '+p[0]+', the supervisor starts it again')
    time.sleep(15)
note('stopped')
