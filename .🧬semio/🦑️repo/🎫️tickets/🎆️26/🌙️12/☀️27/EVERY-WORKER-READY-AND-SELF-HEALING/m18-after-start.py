"""🔭️ Follows g1-m18 after its new start: ends when its ground changes, it starts anew, sends again, its file count falls by 200, or a turn passes 15 minutes. Store records only. Usage: m18-after-start.py [zero]   [sends]   (`zero`, `sends`: do not report the empty list, or that it sends, again)"""
import json,sys,time
S='/Users/Shared/semio-store/v1/origins/g1-m18/';t0=time.time();b=None;top=0;fresh=t0;turn=None;shown=0;seen=sys.argv[1:];b0=None
def rd(n):
    for _ in range(6):
        try:return json.load(open(S+n))
        except (OSError,ValueError): time.sleep(.7)
    return {}
def end(why): print(time.strftime('%H:%M:%S'),'EVENT',why,line,flush=True);sys.exit()
while time.time()-t0<8*3600:
    a,t,h=rd('activity.json'),rd('attest.json'),rd('head.json')
    if not (a and t and h): time.sleep(5);continue
    q=t.get('queue') or {};line=f"ground {t.get('publishGround')} basis {t.get('manifestBasis')} files {t.get('files')} of {t.get('expected')} to write {q.get('checkout')} events {h.get('events')} segment {h.get('segment')} judged {t.get('manifestJudged')} last turn {round((a.get('turnMs') or 0)/1000)} s stage {a.get('stage')}"
    b0=b0 or q.get('checkout');b=b or (t.get('publishGround'),a.get('startedMs'),h.get('hlc'));top=max(top,t.get('files') or 0)
    if a.get('turnMs')!=turn or a.get('stage')=='pause': turn=a.get('turnMs');fresh=time.time()
    if time.time()-shown>600: shown=time.time();print(time.strftime('%H:%M:%S'),line,flush=True)
    if a.get('startedMs')!=b[1]: end('started anew')
    if t.get('publishGround')!=b[0]: end(f'ground was {b[0]}')
    if 'sends' not in seen and h.get('hlc')!=b[2]: end('it sends')
    if top-(t.get('files') or top)>=200: end(f'files fell from {top}')
    c=q.get('checkout')
    if c==0 and 'zero' not in seen and (b0 or 0)>0: end('all files of the fleet are written')
    if time.time()-fresh>900: end('running turn past 15 minutes')
    time.sleep(5)
print('eight hours over')
