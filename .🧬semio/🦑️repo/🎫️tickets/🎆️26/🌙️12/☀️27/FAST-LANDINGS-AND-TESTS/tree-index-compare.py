"""⚖️ Dry runs of today's landing programs and of the index candidates on one stage, niced, one after the other, each with a time limit that ends its whole process group; prints times and differing lines. Never passes --write. Usage from the checkout root: python3 -I tree-index-compare.py <stage> [<rollback folder>] [--limit=1200]"""
import os,signal,subprocess,sys,time
HERE=os.path.dirname(os.path.abspath(__file__));OLD=os.path.join(HERE,"..","..","☀️17","SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE")
def run(path,arguments,limit,log):
    """⏱️ One program in its own process group."""
    started=time.time()
    with open(log,"w",encoding="utf8") as out:
        child=subprocess.Popen([sys.executable,"-I",path,*arguments],stdout=out,stderr=subprocess.STDOUT,start_new_session=True,preexec_fn=lambda:os.nice(19))
        try:code=child.wait(limit)
        except (subprocess.TimeoutExpired,KeyboardInterrupt):os.killpg(child.pid,signal.SIGKILL);child.wait();code="time limit"
    with open(log,encoding="utf8") as out:lines=sorted(l for l in out.read().split("\n") if l and not l.startswith("tree index"))
    return code,lines,time.time()-started
def main():
    limit=int(next((a[8:] for a in sys.argv if a.startswith("--limit=")),1200));arguments=[a for a in sys.argv[1:] if not a.startswith("--")]
    logs=os.path.join(HERE,"🗑️generated");os.makedirs(logs,exist_ok=True)
    pairs=[("dropped-names","dropped-names",arguments)]+([] if len(arguments)>1 else [("apply-stage","apply-stage",arguments)])
    for name,_,args in pairs:
        old=run(os.path.join(OLD,name+".py"),args,limit,os.path.join(logs,f"{arguments[0]}.{name}.old.log"))
        new=run(os.path.join(HERE,name+".index-candidate.py"),args,limit,os.path.join(logs,f"{arguments[0]}.{name}.new.log"))
        print(f"{arguments[0]} {name}: old {old[2]:.1f} s exit {old[0]}, index {new[2]:.1f} s exit {new[0]},","same" if old[:2]==new[:2] else "DIFFERENT")
        for mark,a,b in (("old only",old[1],new[1]),("index only",new[1],old[1])):
            for line in a:
                if line not in b:print(" ",mark,line[:600])
if __name__=="__main__":main()
