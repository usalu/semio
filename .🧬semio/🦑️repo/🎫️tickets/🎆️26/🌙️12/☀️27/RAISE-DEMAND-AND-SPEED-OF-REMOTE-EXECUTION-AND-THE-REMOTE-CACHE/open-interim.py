"""🚪️ Opens one machine for compile units until the lend stage is live (word of the coordinating session, 31 December, 15:10): asks everything open-next.py asks except the lend, then starts three watchers apart from any chat: the first (open-for-units.py) lifts the mark and sets it again at a broken limit, the second (mark-when-silent.py) sets it when the first is gone or silent, the third (close-early-2.py) ends the first at the finer limits. Usage, from the checkout root on the hub: python3 -I open-interim.py <worker> [--look]"""
import importlib.util,os,subprocess,sys,time
H=os.path.dirname(os.path.abspath(__file__))+"/";s=importlib.util.spec_from_file_location("n",H+"open-next.py");n=importlib.util.module_from_spec(s);s.loader.exec_module(n)
w=sys.argv[1];why=[x for x in n.common() if "lend" not in x and "scheduler" not in x]+n.missing(w)
calm=os.path.expanduser("~/.local/share/semio/rce-logs/20261231/calm-m07-m16.log");rows=[r for r in open(calm).read().split("\n") if f" {w} " in r] if w in("g1-m07","g1-m16") else []
if w in("g1-m07","g1-m16") and not (rows and " MET " in rows[-1]):why.append("the calm time its mark asks for is not met: "+(rows[-1] if rows else "no record"))
if sys.argv[2:]==["--look"] or why:sys.exit(f"{w}: "+("; ".join(why) or "nothing missing"))
if subprocess.run(["pgrep","-f",f"open-for-units.py {w} "],capture_output=True).returncode==0:sys.exit("a watcher runs already")
floor,rounds,swap,waits=n.TABLE[w];os.makedirs(n.R,exist_ok=True);log,err,beat=(f"{n.R}/open-{w[3:]}.{e}" for e in("log","err","beat"))
if os.path.exists(beat):os.remove(beat)
apart=lambda *a:subprocess.run([sys.executable,"-I",H+"start-apart.py",err,sys.executable,"-I",*map(str,a)],capture_output=True,text=True)
first=apart(H+"open-for-units.py",w,12,floor,240,log,beat)
if first.returncode:sys.exit("the first watcher did not start: "+first.stderr[-300:])
pid=first.stdout.strip();rest=[apart(H+"mark-when-silent.py",w,pid,beat,log),apart(H+"close-early-2.py",w,pid,log,f"rounds={rounds}",f"swap={swap}","attest=300",f"waiting={waits}","backlog=1000","sandbox=full")]
if any(r.returncode for r in rest):
    os.kill(int(pid),15);sys.exit("a further watcher did not start, the first is ended and sets the mark: "+" ".join(r.stderr[-200:] for r in rest))
print(time.strftime("%T"),w,"watchers",pid,*[r.stdout.strip() for r in rest])
