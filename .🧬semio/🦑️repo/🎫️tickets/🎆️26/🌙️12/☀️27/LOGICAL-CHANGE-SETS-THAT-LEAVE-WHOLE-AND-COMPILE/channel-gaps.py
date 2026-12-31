"""🧊️ The channel between app and plugins stays at 29 until play is released (coordinating session, 31 December: four raises in eight days made 70 of 84 plug-in descriptors out of date). In the form gaps-watch.sh reads: one gap when live's CHANNEL_VERSION is another one, with the machine that sent it. With --machines it also names unsent texts in the hub's copies that hold another number. Usage: python3 -I channel-gaps.py [--machines]"""
import glob,json,os,re,sqlite3,sys,time,zlib
R="/Users/ueli/Documents/semio/";P="🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🦀️.rs";WANT=29;N=re.compile(r"pub const CHANNEL_VERSION: u32 = (\d+);");n=lambda t:int(N.search(t)[1]) if N.search(t) else None
v=n(open(R+P,encoding="utf8").read());L=[]
if v!=WANT:
    last=max(((json.loads(l)["hlc"],f.split("/")[-3]) for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl") if "/._" not in f and time.time()-os.path.getmtime(f)<86400 for l in open(f,encoding="utf8",errors="replace") if '"path":"'+P+'"' in l),default=("0"*13,"unknown"));L=[f"CHANNEL_VERSION is {v}, frozen at {WANT} until play is released | sent by {last[1]} at {time.strftime('%d %H:%M',time.localtime(int(last[0][:13])/1000))} | {P}"]
if "--machines" in sys.argv:
    for f in sorted(glob.glob(os.path.expanduser("~/.local/share/semio/m*-unsent.sqlite"))):
        d=sqlite3.connect("file:"+f+"?mode=ro",uri=True)
        for s,t in d.execute("select sha256,mtime_ms from files where path=?",(P,)):print("   unsent on",os.path.basename(f)[:3],"version",n(zlib.decompress(d.execute("select z from texts where sha256=?",(s,)).fetchone()[0]).decode()),"written",time.strftime("%d %H:%M",time.localtime(t/1000)))
print(time.strftime("%T"),"channel,",len(L),"gaps in",len(L));[print(time.strftime("%d %H:%M"),"chn |",l) for l in L];sys.exit(bool(L))
