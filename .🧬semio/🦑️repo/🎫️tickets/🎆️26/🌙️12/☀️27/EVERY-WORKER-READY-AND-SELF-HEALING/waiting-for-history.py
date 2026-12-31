"""🔔️ Asks publish-reasons.py every ten minutes how many new paths of one machine still wait for git's history, writes each figure with the publish time of the last round, and ends when the count has fallen by at least <drop> from the first. Reads only. Usage: waiting-for-history.py <m03> <drop> <hours>"""
import json,re,subprocess,sys,time
m,drop,end=sys.argv[1],int(sys.argv[2]),time.time()+3600*float(sys.argv[3]);first=None
while time.time()<end:
    try:t=subprocess.run(['nice','-n','19','python3','-I','../LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/publish-reasons.py',m,'20'],capture_output=True,text=True,timeout=280).stdout
    except subprocess.TimeoutExpired:t=''
    a=re.search(r'(\d+) R1 ',t);ok='copy of' in t
    n=int(a[1]) if a else 0 if ok else None
    try:p=json.load(open(f'/Users/Shared/semio-store/v1/origins/g1-{m}/activity.json'))['stages'].get('publish',0)/1000
    except(OSError,ValueError,KeyError):p=None
    print(time.strftime('%T'),n if n is not None else 'no answer','waiting for history | publish',p,'s',flush=True)
    if n is not None:
        first=n if first is None else first
        if n<=first-drop:print('FALLEN from',first,'to',n);sys.exit(0)
    time.sleep(600)
print('end, not fallen by',drop)
