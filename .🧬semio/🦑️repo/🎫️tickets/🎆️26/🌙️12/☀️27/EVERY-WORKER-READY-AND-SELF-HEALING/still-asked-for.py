"""👆️ Whether a machine still works on given files in its rounds: how long ago the store saw the content of each path touched. Unlike publish-reasons.py it does not leave out paths that are live by now, so it can show that relief worked. Reads only. Usage: still-asked-for.py <m15> <minutes> <every s or 0> <hours> <out.tsv> <stage>..."""
import json,os,sqlite3,sys,time
m,mins,every,hours,out=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),float(sys.argv[4]),sys.argv[5]
L=os.path.expanduser('~/.local/share/semio/');B='/Users/Shared/semio-store/v1/';D='/Users/ueli/Documents/semio/'
d=sqlite3.connect(f'file:{L}{m}-unsent.sqlite?mode=ro',uri=True,timeout=60);S={}
for n in sys.argv[6:]:
    for p in json.load(open(L+n+'/stage.json'))['bases']:
        r=d.execute('select sha256 from files where path=?',(p,)).fetchone();S.setdefault(n,[]).append((p,r and r[0]))
end=time.time()+3600*hours
while 1:
    now=time.time()
    try:a=json.load(open(f'{B}origins/g1-{m}/activity.json'))['stages'].get('publish',0)/1000
    except(OSError,ValueError,KeyError):a=None
    for n,rows in S.items():
        ages=[];none=0
        for p,h in rows:
            try:ages.append((now-os.stat(f'{B}blobs/{h[:2]}/{h}').st_mtime)/60)
            except(OSError,TypeError):none+=1
        live=sum(os.path.exists(D+p) for p,_ in rows);ages.sort()
        l='\t'.join(map(str,(time.strftime('%d. %T'),m,n,'files',len(rows),'live',live,f'touched<{mins:g}min',sum(x<mins for x in ages),'median age min',round(ages[len(ages)//2],1) if ages else None,'no content',none,'publish s',a)))
        print(l,flush=True)
        open(out,'a').write(l+'\n')
    if not every or time.time()>end:break
    time.sleep(every)
