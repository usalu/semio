"""🧵️ The state of the hub's NFS service in one minute: threads, unread requests on the connections, processor time, disk, and how regularly the workers' life signs arrive through it (they write one every 5 to 90 s into the store). Reads only. usage: nfsd-before-after.py <label>"""
import json,os,re,statistics as st,subprocess,sys,time
run=lambda *a:subprocess.run(a,capture_output=True,text=True).stdout
B="/Users/Shared/semio-store/v1/origins/";ms=[o for o in os.listdir(B) if re.fullmatch(r"g1-m\d\d",o) and o not in("g1-m04","g1-m05","g1-m09","g1-m13","g1-m19")]
def cpu():
    p=run("pgrep","-x","nfsd").split()[0];r,t=run("ps","-o","rss=,time=","-p",p).split();x=[float(v) for v in t.split(":")];return int(r)/1024,x[0]*60+x[1] if len(x)==2 else x[0]*3600+x[1]*60+x[2]
print(f"== {sys.argv[1]} {time.strftime('%H:%M:%S')} threads",run("sysctl","-n","vfs.generic.nfs.server.nfsd_thread_count","vfs.generic.nfs.server.nfsd_thread_max").split(),"load",os.getloadavg()[0])
disk=subprocess.Popen(["iostat","-d","-c","2","-w","55","disk0"],stdout=subprocess.PIPE,text=True);m0,c0=cpu();t0=time.time();conn=[];byte=[];age={o:[] for o in ms};lat=[]
while time.time()-t0<55:
    q=[int(l.split()[1]) for l in run("netstat","-anp","tcp").splitlines() if len(l.split())>5 and l.split()[3].endswith(".2049") and l.split()[5]=="ESTABLISHED"];conn.append(sum(x>0 for x in q));byte.append(sum(q))
    for o in ms:
        try:
            s=os.stat(B+o+"/attest.json").st_mtime;w=json.load(open(B+o+"/attest.json"))["wallMs"]/1000;age[o].append(time.time()-s);lat.append(s-w)
        except (OSError,ValueError,KeyError):pass
    time.sleep(2)
m1,c1=cpu();d=disk.communicate()[0].strip().split("\n")[-1].split()
print(f"connections with unread requests: mean {st.mean(conn):.1f}, most {max(conn)} of {len(q)}, over {len(conn)} looks | unread bytes, most {max(byte)}");print(f"nfsd: {m1:.0f} MB, {(c1-c0)/(time.time()-t0)*100:.0f} % of a core | disk: {d[1]} operations/s, {d[2]} MB/s")
o={k:max(v) for k,v in age.items() if v};print("oldest life sign seen, seconds: median %.0f, worst %.0f (%s)"%(st.median(o.values()),max(o.values()),max(o,key=o.get)),"| written to arrived, seconds: median %.1f, worst %.1f (clocks differ a little)"%(st.median(lat),max(lat)))
