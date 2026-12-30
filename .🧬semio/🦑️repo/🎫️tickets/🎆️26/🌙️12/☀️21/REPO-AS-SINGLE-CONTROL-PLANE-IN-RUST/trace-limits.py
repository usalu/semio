import os,re,subprocess,sys,threading,time,queue
binary=sys.argv[1]; runs=int(sys.argv[2])
file="🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🦀️.rs"
for run in range(runs):
    start=time.perf_counter()
    child=subprocess.Popen([binary,"limits",file,"--language","en"],stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,env={**os.environ,"SEMIO_REPO_PROFILE":"1"})
    marks=[];profile=[]
    for line in child.stdout:
        at=round((time.perf_counter()-start)*1000)
        if line.startswith("Limits:"): marks.append((at,line[8:40].strip()))
        elif re.match(r"\d+\t",line) or line.startswith("#total"): profile.append(line.rstrip().split("\t"))
    child.wait(); end=round((time.perf_counter()-start)*1000)
    phases=" ".join(f"{p[2]}@{p[3]}+{p[4]}" for p in profile if len(p)>4)
    print(f"run {run} end {end} exit {child.returncode} | "+" | ".join(f"{at} {text[:24]}" for at,text in marks)+" | "+phases,flush=True)
    time.sleep(float(sys.argv[3]) if len(sys.argv)>3 else 0)
