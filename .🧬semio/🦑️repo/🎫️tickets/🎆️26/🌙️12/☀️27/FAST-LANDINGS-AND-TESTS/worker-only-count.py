"""🧮️ The worker-only runs per hour: results by exit code, seconds on the workers, longest wait, and why workers refused. Usage: python3 -I worker-only-count.py [<YYYY-MM-DD HH:MM> from]"""
import collections,json,os,sys,time
F=os.path.expanduser('~/.local/share/semio/worker-only-line/runs.jsonl');a=time.mktime(time.strptime(sys.argv[1],'%Y-%m-%d %H:%M')) if len(sys.argv)>1 else 0
H=collections.defaultdict(list)
for l in open(F,encoding='utf8'):
    try:r=json.loads(l)
    except ValueError:continue
    if r['atMs']/1000>=a:H[time.strftime('%d %H:00',time.localtime(r['atMs']/1000))].append(r)
N={0:'green',1:'red',3:'unusable',4:'no case',5:'banned',75:'no worker'}
for h,rows in sorted(H.items()):
    done=[r for r in rows if 'code' in r];ran=[r for r in done if r.get('worker')];c=collections.Counter(N.get(r['code'],r['code']) for r in done);why=collections.Counter((r['why']) for r in rows if 'refused' in r)
    print(h,'| results',len(done),dict(c),'| on workers',round(sum(r['seconds'] for r in ran)/60,1),'min',dict(collections.Counter(r['worker'] for r in ran)),'| longest from start to result',max([r['sinceStart'] for r in done],default=0)//60,'min | refusals',dict(why.most_common(6)))
