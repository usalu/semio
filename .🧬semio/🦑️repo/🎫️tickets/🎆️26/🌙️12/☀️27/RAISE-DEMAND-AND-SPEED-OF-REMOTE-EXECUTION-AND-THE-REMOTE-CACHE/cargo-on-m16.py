"""🦀️ The owed trial of the class `cargo` on g1-m16: stands in the line of the machine (`m16_line.py`) until it has room, reads its ten tool pointers, runs one `cargo check` of a small package through class-trial.py (every mark returns also after a kill), reads the pointers again. Usage, from the checkout root on the hub: python3 -I cargo-on-m16.py <MB> <Cargo.toml> ; exit 0: the check passed, 1: it failed, 2: not taken."""
import os,subprocess,sys,time
HERE=os.path.dirname(os.path.abspath(__file__))+"/";W="g1-m16";need,manifest=int(sys.argv[1]),sys.argv[2];HOME=os.path.expanduser("~/");os.environ.update(SEMIO_REPO_SELF_REINSTALL="off",BUN_RUNTIME_TRANSPILER_CACHE_PATH="0")
sys.path.insert(0,HERE);from m16_line import Line
say=lambda *w:print(time.strftime("%H:%M:%S"),*w,flush=True)
def pointers():
    r=subprocess.run(["python3","-I",HERE+"watch-publications.py","once",W],capture_output=True,text=True);say("tools:",(r.stdout+r.stderr).strip()[-300:])
for _ in range(6):
    with Line(need+200,say):
        pointers();log=HOME+".local/share/semio/rce-logs/on-m16/"+time.strftime("%m%d-%H%M%S-cargo.log")
        subprocess.run(["python3","-I",HERE+"class-trial.py","cargo",W,log,"900","--",HOME+".local/bin/bun",HERE+"offer-cargo.ts",W,str(need),manifest]);pointers()
    text=open(log).read();out=open(log+".out",errors="replace").read() if os.path.exists(log+".out") else "";say("log",log,"| marks as before" if "marks as before" in text else "| ATTENTION, MARKS MAY DIFFER");say(out.strip()[-1500:])
    if '"kind": "done"' in out:sys.exit(0 if '"exitCode": 0' in out else 1)
    time.sleep(120)
sys.exit(2)
