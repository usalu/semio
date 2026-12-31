"""⏰️ How many calls surely waited longer than a limit in the memory queue of a machine: the depth at the start of the window minus every fall seen inside it (each fall counted against the old ones). Falls hidden between two samples are not seen. Reads only the store. Usage: waited-too-long.py [minutes] [1 = ten seconds, 2 = one minute]"""
import glob,importlib.util,os,sys,time
D=os.path.dirname(os.path.abspath(__file__));lim=int(sys.argv[1]) if len(sys.argv)>1 else 30;TIER=int(sys.argv[2]) if len(sys.argv)>2 else 1;sys.argv=['x']
q=importlib.util.spec_from_file_location('s',D+'/standing-programs.py');s=importlib.util.module_from_spec(q);q.loader.exec_module(s)
print(f'machine | samples from | queue now | surely waiting over {lim} min: now, most at once (when) | hours with at least one')
for p in sorted(glob.glob(s.S+'g1-*/')):
    o=os.path.basename(p[:-1])
    try:c=s.series(o,'build.tasks.queued',TIER)
    except (OSError,ValueError,AssertionError):continue
    if not c or time.time()-c[-1][0]/1000>900:continue
    best=(0,0);n=0;now=0;fall=[0]
    for a,b in zip(c,c[1:]):fall.append(fall[-1]+max(0,a[3]-b[1]))
    j=0
    for i in range(len(c)):
        while c[i][0]-c[j+1][0]>=lim*60000 if j+1<=i else False:j+=1
        if c[i][0]-c[j][0]<lim*60000:continue
        k=max(0,c[j][3]-(fall[i]-fall[j]));now=k;n+=k>0
        if k>best[0]:best=(k,c[i][0])
    print(o[3:],'|',s.T(c[0][0]),'|',int(c[-1][3]),'|',int(now),',',int(best[0]),s.T(best[1]) if best[1] else '-','|',round(n*(10 if TIER==1 else 60)/3600,1))
