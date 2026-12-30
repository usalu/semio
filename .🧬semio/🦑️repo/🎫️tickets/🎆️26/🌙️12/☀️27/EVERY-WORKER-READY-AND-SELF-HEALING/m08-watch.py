"""🚨️ Watches m08, whose sending waits only for its rebaseline to end: says at once when a new own event appears in its journal, its sync restarts, or its queue is empty. Reads published records only."""
import glob,json,os,time
S='/Users/Shared/semio-store/v1/origins/g1-m08/';end=time.time()+10*3600;say=lambda *a:print(time.strftime('%H:%M:%S'),*a,flush=True)
def last():
    t=0
    for f in sorted(f for f in glob.glob(S+'segments/*.jsonl') if '/._' not in f)[-2:]:
        for l in open(f,errors='replace'):
            i=l.find('"hlc":"')
            if i>=0 and l[i+7:i+20].isdigit(): t=max(t,int(l[i+7:i+20]))
    return t
a=json.load(open(S+'activity.json'));s0=a['startedMs'];t0=last();say('start, last own event',time.strftime('%d %H:%M',time.localtime(t0/1000)));q=None
while time.time()<end:
    try:
        x=json.load(open(S+'activity.json'));n=json.load(open(S+'attest.json'))['queue']['checkout']
        if last()>t0: say('EVENT: m08 SENDS its own changes again');break
        if x['startedMs']!=s0: say('EVENT: its sync restarted');break
        zero=globals().get('zero') if n==0 else None
        if n==0 and zero is None: zero=time.time();say('queue 0 for a reading')
        if n==0 and time.time()-zero>120: say('EVENT: its queue has been empty for two minutes, the rebaseline can end now');break
        if q is None or abs(n-q)>=1500: q=n;say('files to write',n)
    except (OSError,ValueError,KeyError): pass
    time.sleep(15)
