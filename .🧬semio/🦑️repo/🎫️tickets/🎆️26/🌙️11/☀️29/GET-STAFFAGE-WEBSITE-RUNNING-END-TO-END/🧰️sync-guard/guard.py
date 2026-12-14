"""🛎️ Puts back staffage and staffage ticket files that the sync replaced with an older edit; stops with a report on anything else."""
import glob,hashlib,os,shutil,sys,time
root='/Users/ueli/Documents/semio/';lost=root+'.cache/f/lost/'
S='🎓️teaching/🏛️architecture/🧍️staffage'
names=sorted(os.listdir(os.path.expanduser('~/Library/Caches/semio-staffage-safety/2026-12-13-0150/tickets')))
bases=[S+'/',*open(os.path.dirname(os.path.abspath(__file__))+'/own.txt',encoding='utf-8').read().split('\n')[:-1],*(p[len(root):]+'/' for n in names for p in glob.glob(root+'.🧬semio/🦑️repo/🎫️tickets/*26/*/*/'+n))]
sha=lambda p:hashlib.sha1(open(p,'rb').read()).hexdigest()
stamp=lambda t:time.strftime('%m-%d %H:%M:%S',time.localtime(t))
done=set();count={};begun=time.time();since=time.mktime((2026,12,13,2,0,0,0,0,-1))
def entries():
    for e in os.listdir(lost):
        for d,_,fs in os.walk(lost+e):
            for f in fs:
                if os.stat(d+'/'+f).st_ctime>=since:yield e,d+'/'+f
def step():
    alarm=[]
    for e,p in list(entries()):
        rel=p[len(lost+e)+1:]
        key=(p,os.stat(p).st_ctime)
        if key in done or not any(rel.startswith(b) for b in bases):continue
        done.add(key);live=root+rel;own=os.stat(p);incoming=int(e.split('-')[0])/1000
        if not os.path.exists(live):alarm.append('REMOVED BY SYNC '+rel);continue
        if sha(live)==sha(p):continue
        now=os.stat(live)
        if now.st_mtime>own.st_ctime+5 and own.st_ctime<begun:continue
        if own.st_mtime<=incoming:
            if now.st_mtime<=own.st_ctime+5:
                alarm.append(f'NEWER INCOMING ({stamp(incoming)} over {stamp(own.st_mtime)}) '+rel)
            continue
        if now.st_mtime>own.st_ctime+5:alarm.append('EDITED AFTER REPLACEMENT '+rel);continue
        count[rel]=count.get(rel,0)+1
        if count[rel]>3:alarm.append('REPLACED AGAIN AND AGAIN '+rel);continue
        tmp=live+'.restore';shutil.copy2(p,tmp);os.replace(tmp,live)
        print(stamp(time.time()),'restored, ours',stamp(own.st_mtime),'incoming',stamp(incoming),rel,flush=True)
    for text in alarm:
        if S not in text:print(stamp(time.time()),text,flush=True)
    return [text for text in alarm if S in text]
while True:
    alarm=step()
    houses=len(glob.glob(root+S+'/🗂️catalog/🏠️houses/*/🎭️styles/*/🔣️.json'));free=shutil.disk_usage('/System/Volumes/Data').free>>30
    if houses!=40:alarm.append(f'HOUSE STYLE FILES {houses}')
    if free<25:alarm.append(f'DISK LOW {free} GB')
    if alarm:print(*alarm,sep='\n');break
    if 'once' in sys.argv:break
    time.sleep(10)
