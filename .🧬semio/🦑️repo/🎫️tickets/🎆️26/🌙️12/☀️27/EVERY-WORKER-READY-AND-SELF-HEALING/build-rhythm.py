"""🥁️ Which builds begin and end on every worker, from the running subjects each publishes (its largest only): start time, length when last seen, owner. A build shorter than the publishing step can be missed. Reads only. Usage: build-rhythm.py <minutes> <out.tsv>"""
import json,os,re,sys,time
S='/Users/Shared/semio-store/v1/origins/';end=time.time()+60*float(sys.argv[1]);B={}
def write():
    with open(sys.argv[2],'w') as f:
        f.write('machine\tpid\tbegan\tlast_seen\tseconds\tmax_MB\towner\n')
        for (m,p),b in sorted(B.items(),key=lambda x:(x[0][0],x[1][0])):f.write('\t'.join(map(str,(m[3:],p,time.strftime('%T',time.localtime(b[0])),time.strftime('%T',time.localtime(b[1])),b[2],b[3],b[4])))+'\n')
while time.time()<end:
    for m in os.listdir(S):
        try:d=json.load(open(S+m+'/memory.json'))
        except(OSError,ValueError):continue
        t=d.get('atMs',0)/1000
        if time.time()-t>120 or not isinstance(d.get('subjects'),dict):continue
        for x in d['subjects'].get('top',[]):
            if x['kind']!='cargo':continue
            k=(m,x['pid']);b=B.setdefault(k,[t-x['elapsedSeconds'],t,0,0,re.sub(r'\s+',' ',x['owner'])[:110]]);b[1],b[2],b[3]=t,x['elapsedSeconds'],max(b[3],x['megabytes'])
    write();time.sleep(5)
