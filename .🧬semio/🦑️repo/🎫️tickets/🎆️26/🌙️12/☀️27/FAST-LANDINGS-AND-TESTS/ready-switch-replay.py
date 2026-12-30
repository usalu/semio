"""🚦️ Replays the hub that announces a version and switches to it when enough workers hold it, on the edits and publications of 28 December, 18:00 to 23:30. 17 workers, build times drawn from the measured renewals. A refused minute: a hub job names a version this worker does not hold. Reads only. Usage: python3 -I ready-switch-replay.py"""
import os,random,sys
D=os.path.dirname(os.path.abspath(__file__));src=open(D+'/hub-clock-replay.py',encoding='utf8').read().split('def run(')[0];sys.argv=['x','4.5'];exec(src)
MEASURED=[5.2,4.3,4.7,6.2,7.8,6.2,5.2,6.3,7.2,1.2,.7,2.8,4.8,8.3,2.0,15.8,6.0,5.7,8.8,5.0,1.8,9.6,2.3,4.8,5.8,4.5,5.3,5.5,8.2,5.5,15.3,8.5,12.0,13.2,8.5,10.5,11.8]
N=17;HUB=150;STEP=10;KEEP=3
def replay(starts,share,limit,seed,slow=1.0):
    """`share` of the workers must hold the announced version before the hub names it, at the latest `limit` minutes after the announcement; share 0: at once. One announcement at a time, the newest waits."""
    rng=random.Random(seed);held=[[0] for _ in range(N)];busy=[None]*N;queue=[(t+HUB,ver(t-SETTLE)) for t in starts];hub=0;open_=None;refused=[0]*N;builds=switches=0;lag=[]
    for t in range(int(a),int(z),STEP):
        if open_ is None and queue and queue[0][0]<=t:
            due=[q for q in queue if q[0]<=t];queue=queue[len(due):]
            if due[-1][1]!=hub:open_=(t,due[-1][1])
        want=open_[1] if open_ else hub
        for w in range(N):
            if busy[w] and t>=busy[w][0]:held[w].append(busy[w][1]);busy[w]=None;builds+=1
            if busy[w] is None and want not in held[w][-KEEP:]:busy[w]=(t+rng.choice(MEASURED)*60*slow,want)
        if open_:
            have=sum(open_[1] in h[-KEEP:] for h in held)
            if have>=share*N or t-open_[0]>=limit*60:hub=open_[1];lag.append((t-open_[0])/60);switches+=1;open_=None
        for w in range(N):refused[w]+=hub not in held[w][-KEEP:]
    return builds/N,sum(refused)/N*STEP/60,max(refused)*STEP/60,switches,sorted(lag)[len(lag)//2] if lag else 0,max(lag or [0])
real=[p-HUB for p in today]
print('publications',len(real),'by the clock',len(slots()),'measured build times',len(MEASURED),'median',sorted(MEASURED)[len(MEASURED)//2])
print('way | renewals per worker | refused min of 330, mean | worst worker | switches | new version waits, median min | longest')
for name,starts in (('hub as today',real),('hub by the clock',slots())):
    for share,limit in ((0,0),(.5,10),(.8,15),(.9,20),(1,30)):
        for slow in (1.0,1.7):
            rows=[replay(starts,share,limit,s,slow) for s in range(20)];m=[sum(c)/len(rows) for c in zip(*rows)]
            print(f'{name}, {"at once" if share==0 else f"{share:.0%} ready, at most {limit} min"}, builds x{slow} | '+' | '.join(f'{x:.1f}' for x in m))
