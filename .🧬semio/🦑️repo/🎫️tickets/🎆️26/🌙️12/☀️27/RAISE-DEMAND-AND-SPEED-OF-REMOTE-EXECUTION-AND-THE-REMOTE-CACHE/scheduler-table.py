"""📋️ Counts per window what the scheduler of the hub logged: refusals by cause, retries, declines, failures, completions. Read only. Usage, from the checkout root: python3 -I scheduler-table.py <HH:MM> <HH:MM>…  (windows between neighbours, local time)"""
import collections,glob,re,sys,time
off=-time.timezone;day=time.strftime("%Y-%m-%d ");marks=[time.strftime("%Y-%m-%dT%H:%M",time.gmtime(time.mktime(time.strptime(day+x,"%Y-%m-%d %H:%M")))) for x in sys.argv[1:]]
rows=[collections.Counter() for _ in marks[1:]];why=[collections.Counter() for _ in marks[1:]];other=collections.Counter()
for path in sorted(glob.glob(".cache/f/sidecars/build-scheduler.log*"),reverse=True):
    for line in open(path,errors="replace"):
        at=line[:16]
        i=next((k for k in range(len(marks)-1) if marks[k]<=at<marks[k+1]),None)
        if i is None:continue
        m=re.match(r"\S+ scheduler (\w+)",line)
        if not m:continue
        rows[i][m[1]]+=1
        if m[1]=="refused":
            c=re.search(r"by \S+: ([a-z-]+)",line);why[i][c[1] if c else "?"]+=1
        if re.search(r"failed.{0,40}\b14\b|refusalMegabytes",line):rows[i]["'failed 14'"]+=1
for k,(r,w) in enumerate(zip(rows,why)):print(sys.argv[1+k],"-",sys.argv[2+k],dict(r.most_common(12)));print("     refused by cause",dict(w.most_common(12)))
