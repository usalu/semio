"""🩺️ Follows one Mac around a restart of `fseventsd`, once a minute, from its published records: sync process (start time), whether it may send, last thing sent and taken in, size of fseventsd by its own guard, swap, pressure, last taking over of the tool, waiting requests. Says CHANGED when fseventsd shrinks below half or its entry goes, and 5 and 15 minutes later a summary; RING and end when the sync has a new start, stops sending or its record is older than 10 minutes. Reads only. Usage: fseventsd-watch.py <g1-m16> <hours>"""
import json,os,sys,time
m,h=sys.argv[1],float(sys.argv[2]);O=f'/Users/Shared/semio-store/v1/origins/{m}/';f=lambda t:time.strftime('%T',time.localtime(t/1000)) if t else '-'
def J(n):
    try:return json.load(open(O+n))
    except (OSError,ValueError):return {}
def sent():
    try:D=O+'segments/';return max(os.path.getmtime(D+x) for x in os.listdir(D) if x.endswith('.jsonl') and not x.startswith('._'))*1000
    except (OSError,ValueError):return 0
def look():
    d,a,b,p,w,s=J('memory.json'),J('attest.json'),J('activity.json'),J('promoted.json'),J('waiters.json'),J('host.json')
    return {'sync':b.get('startedMs'),'ground':a.get('publishGround'),'record':b.get('wallMs',0),'fse':next((x['megabytes'] for x in d.get('daemons') or [] if x['name']=='fseventsd'),0),'at':d.get('atMs'),'swap':d.get('host',{}).get('swapUsedMegabytes'),'free':d.get('host',{}).get('availableMegabytes'),'level':d.get('level'),'tool':p.get('promotedAtMs'),'wait':w.get('count'),'inc':(a.get('queue')or{}).get('incoming'),'round':round((b.get('turnMs')or 0)/1000),'sent':sent(),'stage':b.get('stage')}
first=look();changed=None;marks=[5,15];end=time.time()+h*3600
def line(r):return f"sync since {time.strftime('%d. %T',time.localtime(r['sync']/1000)) if r['sync'] else '-'} {r['ground']} | fseventsd {r['fse']} MB (guard {f(r['at'])}) | swap {r['swap']} free {r['free']} {r['level']} | waiting requests {r['wait']} tool {f(r['tool'])} | changes to take in {r['inc']}, round {r['round']} s, last sent {f(r['sent'])}"
print(time.strftime('%T'),m,'BEFORE',line(first),flush=True);n=0
while time.time()<end:
    time.sleep(20);r=look()
    if not r['sync']:continue
    why=['new start of the sync'] if r['sync']!=first['sync'] else []
    if r['ground']!=first['ground'] and r['ground']:why.append(f"sending: {first['ground']} -> {r['ground']}")
    if time.time()-r['record']/1000>600:why.append('its record is older than 10 minutes')
    if why:print(time.strftime('%T'),'RING',m,'; '.join(why),'|',line(r));sys.exit()
    if changed is None and first['fse']>4096 and r['at'] and r['fse']<first['fse']/2:changed=time.time();print(time.strftime('%T'),'CHANGED: fseventsd is small now |',line(r),flush=True)
    if changed and marks and time.time()-changed>=marks[0]*60:
        print(time.strftime('%T'),f'{marks[0]} MINUTES AFTER |',line(r),flush=True);marks.pop(0)
        if not marks:sys.exit()
    n+=1
    if n%3==0:print(time.strftime('%T'),line(r),flush=True)
