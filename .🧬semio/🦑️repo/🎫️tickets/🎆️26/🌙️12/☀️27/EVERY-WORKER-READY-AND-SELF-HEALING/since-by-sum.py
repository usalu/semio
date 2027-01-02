"""🕘️ What was written on a Mac after <HH:MM> today, by sum: takes the newest list of all its files, asks the Mac only for the sums of those files, and says where each text stands (live, a journal, here, nowhere). What stands nowhere is copied here. Usage: since-by-sum.py <m14> <HH:MM>"""
import collections,glob,gzip,importlib.util,os,sys,time
sys.dont_write_bytecode=True;s=importlib.util.spec_from_file_location("wb",os.path.join(os.path.dirname(os.path.abspath(__file__)),"whole-by-sum.py"));w=importlib.util.module_from_spec(s);s.loader.exec_module(w)
m,at=sys.argv[1:3];n=time.localtime();since=time.mktime((n.tm_year,n.tm_mon,n.tm_mday,*map(int,at.split(":")),0,0,0,-1));F=sorted(glob.glob(f"{w.R}g1-{m}.files-*.tsv.gz"))[-1];T={};all_=0
for l in gzip.open(F,"rt",encoding="utf8"):
    p,b,t=l.rstrip("\n").split("\t");all_+=1
    if int(t)/1000>=since:T[p]=(int(b),int(t)/1000)
J,A,S,_=w.journals();G=w.sums(m,[p for p in T if T[p][0]<=w.MOST],2,T) or {};H=w.live(list(T));V={p:w.verdict(p,G.get(p),T[p][0],H[p],J,A,S) for p in T};N=[p for p in V if V[p]=="NOWHERE"];u=w.program();o=u.own();rows=[]
if N:o.carried=lambda x,**k:set();rows=u.keep(m,[(p,T[p][0],T[p][1],"by sum") for p in N],o,skip=lambda P:set())
print(time.strftime("%T"),m,"list",os.path.basename(F),all_,"files, written since",at,len(T),dict(collections.Counter(V.values())),"| copied:",dict(collections.Counter(r[4] for r in rows)))
for p in sorted(V,key=lambda p:-T[p][1]):
    if V[p] not in("same as live","sent, this path"):print(" ",time.strftime("%T",time.localtime(T[p][1])),T[p][0],V[p],p)
