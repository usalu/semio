"""📉️ How deep the free disk of each machine fell during its runs of one readiness stage, from the published ring of one-minute host samples (series `host.disk.free`, one day). The fall counts every writer of the machine. Usage: disk-during-stage.py [stage=dependencies] [since "2026-12-30 00:00"]"""
import json,os,struct,sys,time
S='/Users/Shared/semio-store/v1/origins/';stage=sys.argv[1] if len(sys.argv)>1 else 'dependencies';since=time.mktime(time.strptime(sys.argv[2] if len(sys.argv)>2 else '2026-12-30 00:00','%Y-%m-%d %H:%M'))*1000
def samples(o,tier=2,name='host.disk.free'):
    b=open(f'{S}{o}/metrics/t{tier}.ring','rb').read();assert b[:4]==b'SMRG'
    step,rows,series,_,size,start=struct.unpack_from('<6I',b,8);names=b[64:start].split(b'\0')[0].decode().split('\n')[:series];k=names.index(name);out=[]
    for r in range(rows):
        at=start+r*size;ms=struct.unpack_from('<Q',b,at)[0]
        if ms<1.7e12 or ms>2e12:continue
        low,high,total,last,count=struct.unpack_from('<4dI',b,at+12+k*36)
        if count:out.append((ms,low,high,last))
    return sorted(out),step
if __name__=='__main__':
    T=lambda ms:time.strftime('%H:%M',time.localtime(ms/1000));G=2**30
    for o in sorted(os.listdir(S)):
        try:
            if time.time()-os.path.getmtime(S+o+'/host.json')>900:continue
            runs=[(r['startedMs'],r['endedMs'],r['outcome'],r['digest'][:6]) for r in json.load(open(S+o+'/ready-timings.json'))['runs'] if r['stage']==stage and r['startedMs']>=since];x,_=samples(o)
        except (OSError,ValueError,AssertionError):continue
        begun=S+o+f'/ready-log-{stage}-containment.txt';b=os.path.getmtime(begun)*1000 if os.path.exists(begun) else 0
        if b>since and b>max([r[1] for r in runs] or [0])-5000:runs.append((b,time.time()*1000,'RUNNING or handed over','-'))
        for a,e,how,digest in runs:
            before=[y for y in x if y[0]<=a][-1:];during=[y for y in x if a-60000<y[0]<=e+60000];after=[y for y in x if y[0]>e+60000][:3]
            if before and during:print(o[3:],T(a),T(e),digest,how,f"| before {before[0][3]/G:.2f}, lowest {min(y[1] for y in during)/G:.2f}, fall {(before[0][3]-min(y[1] for y in during))/G:.2f} GiB, end {during[-1][3]/G:.2f}",f"| now {x[-1][3]/G:.2f}")
