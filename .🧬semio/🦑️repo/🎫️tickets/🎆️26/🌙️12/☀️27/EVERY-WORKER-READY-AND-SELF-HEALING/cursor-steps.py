"""👣️ Writes down every step of one machine's reading position in the hub's journal: when, from which to which time of the journal, and its last round. Reads only. Usage: cursor-steps.py <g1-m18> <minutes>"""
import json,os,sys,time
S='/Users/Shared/semio-store/v1/origins/';D=S+'g1-server/segments/';m=sys.argv[1];end=time.time()+60*float(sys.argv[2]);last=None
def at(c):
    try:
        with open(D+f"{c['segment']:012}.jsonl",'rb') as f:
            f.seek(c['bytes'])
            for l in f:
                try:e=json.loads(l)
                except ValueError:continue
                if e.get('path'):return int(e['hlc'].split('-')[0])/1000
    except OSError:pass
while time.time()<end:
    try:a=json.load(open(S+m+'/attest.json'));y=json.load(open(S+m+'/activity.json'))
    except(OSError,ValueError):time.sleep(5);continue
    c=a['cursors']['g1-server'];k=(c['segment'],c['bytes'])
    if k!=last:
        t=at(c);print(time.strftime('%T',time.localtime(a['wallMs']/1000)),k,'next unread from',time.strftime('%T',time.localtime(t)) if t else 'nothing left','| behind',round((a['wallMs']/1000-t)/60,1) if t else 0,'min | round',round(y['turnMs']/1000),'follow',round(y['stages'].get('follow',0)/1000,1),'publish',round(y['stages'].get('publish',0)/1000,1),flush=True);last=k
    time.sleep(5)
