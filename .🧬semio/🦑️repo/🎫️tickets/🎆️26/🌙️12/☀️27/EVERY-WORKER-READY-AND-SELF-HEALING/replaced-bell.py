"""🔔️ Rings (and only rings) when one machine replaces more than <n> newer texts of others that it did not know within ten minutes. Looks at the size of its journal each minute and reads the journals only when it has grown; ends at the first ring. Usage: replaced-bell.py <g1-m01> <n> <hours>"""
import os,subprocess,sys,time
m,n,end=sys.argv[1],int(sys.argv[2]),time.time()+3600*float(sys.argv[3])
D=f'/Users/Shared/semio-store/v1/origins/{m}/segments/';size=lambda:sum(os.path.getsize(D+x) for x in os.listdir(D) if x.endswith('.jsonl') and not x.startswith('._'));seen=size()
while time.time()<end:
    now=size()
    if now==seen:time.sleep(60);continue
    seen=now
    out=f'/private/tmp/claude-501/s/767652721598/scratchpad/bell-{m}.tsv'
    try:r=subprocess.run(['python3','what-went-out.py',m,str(time.time()-600),out],capture_output=True,text=True,timeout=120)
    except subprocess.TimeoutExpired:r=None
    if r and r.returncode==0:
        rows=[l.rstrip('\n').split('\t') for l in open(out)];bad=[x for x in rows if x[2].startswith('REPLACED')]
        if len(bad)>n:
            print(time.strftime('%T'),'RING',m,'replaced',len(bad),'texts it did not know in ten minutes, of',len(rows),'entries');[print('  ',x[0],'was',x[3],x[4],x[6]) for x in bad[:20]];sys.exit(0)
    time.sleep(60)
print('end without a ring')
