"""⚡️ Who starts the programs that live only for milliseconds: looks without a pause for some seconds (one core), writes each new process with its starter's chain and, for a starter that is a waiting loop, the session's shell snapshot; prints the share seen of all process numbers given out. usage: python3 -I short-lived.py [seconds, default 40]"""
import collections,importlib.util,os,re,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));src=open(T+"/hub-load-by-delta.py",encoding="utf8").read();exec(src[:src.index("def top():")].replace("int(sys.argv[1]) if len(sys.argv)>1 else 120","40"));S=int(sys.argv[1]) if len(sys.argv)>1 else 40
def info2(pid):
    b=ctypes.create_string_buffer(136)
    if lib.proc_pidinfo(pid,3,0,b,136)<136:return None
    f=struct.unpack_from("<12I",b.raw);return f[4],b.raw[48:64].split(b"\0")[0].decode(errors="replace")
known=pids();who={p:(name(p,(info2(p) or (0,"?"))[1],args(p)),(info2(p) or (0,"?"))[0],args(p)[:400]) for p in known};a=subprocess.Popen(["/usr/bin/true"]);a.wait();end=time.time()+S;new=[];gone=0;began={};life=[]
while time.time()<end:
    now=pids()
    for p in now-known:
        i=info2(p);began[p]=time.time()
        if i:who[p]=(name(p,i[1],args(p)),i[0],args(p)[:400]);new.append(p)
        else:gone+=1
    for p in known-now:
        if p in began:life.append((who.get(p,("?",))[0],time.time()-began[p]))
    known=now
z=subprocess.Popen(["/usr/bin/true"]);z.wait();turn=(z.pid-a.pid)%99999
def root(p):
    c=[];p=who[p][1]
    while p in who and p>1 and len(c)<12:c.append(who[p][0]);p=who[p][1]
    c=[re.sub(r"\.claude/shell-snapshots/snapshot-zsh-(\w+)\.sh",r"SESSION \1",x) for x in c if x!="?" and not x.startswith(("disclaimer","Claude"))]
    d=[x for i,x in enumerate(c) if i==0 or x!=c[i-1]];return " < ".join(d[:4])
print(time.strftime("%H:%M:%S"),f"given out {turn} = {turn/S:.0f}/s, seen {len(new)}, gone before a look {gone}")
c=collections.defaultdict(float);n=collections.Counter()
for k,l in life:n[k]+=1;c[k]+=l
print("ended in the time, by program: number, mean life ms");[print(f"{v:6} {1000*c[k]/v:7.0f}  {k[:100]}") for k,v in n.most_common(22)]
print("by the top of the chain");[print(f"{v:6} {v/S:5.1f}/s  {k[:170]}") for k,v in collections.Counter((who[p][0] or "?")[:40]+"  <=  "+root(p) for p in new).most_common(45)]
