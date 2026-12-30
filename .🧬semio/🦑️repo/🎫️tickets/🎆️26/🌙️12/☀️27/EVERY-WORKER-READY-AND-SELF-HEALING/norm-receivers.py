"""📥 Did the machines take norm: per machine how far its cursor on the hub's journal is behind the last norm entry, what waits in its list, and how many of the waiting contents are norm's. Usage: norm-receivers.py [m16 m21 …]"""
import glob,json,os,sys,time
S='/Users/Shared/semio-store/v1/origins/';M=sys.argv[1:] or ['m16','m21','m17','m07','m18','m10','m14','m11','m15','m20','m06','m03','m01','m02','m22','m08'];N={};last=(0,0);cnt=0
for f in sorted(glob.glob(S+'g1-server/segments/*.jsonl'))[-4:]:
    o=0;seg=int(os.path.basename(f)[:-6])
    for l in open(f,'rb'):
        o+=len(l)
        if '📕️norm'.encode() in l:
            e=json.loads(l)
            if int(e['hlc'][:13])>1798557300000 and e.get('sha256'): N[e['sha256']]=(seg,o);last=(seg,o);cnt+=1
print(time.strftime('%T'),'hub: norm entries in its last journals',cnt,'last at',last)
for m in M:
    try:a=json.load(open(S+f'g1-{m}/attest.json'))
    except (OSError,ValueError): print(m,'?');continue
    c=a['cursors'].get('g1-server',{});k=(c.get('segment',0),c.get('bytes',0));B=a['queue'].get('blobs') or [];u=sum(1 for v in N.values() if v>k)
    print('  ',m,'norm entries not read yet',u,'| waits',a['queue']['incoming'],'of the',len(B),'named are norm:',sum(b in N for b in B),'| missing',a['expected']-a['files'],'| report',round(time.time()-a['wallMs']/1000),'s old | ground',a.get('publishGround'))
