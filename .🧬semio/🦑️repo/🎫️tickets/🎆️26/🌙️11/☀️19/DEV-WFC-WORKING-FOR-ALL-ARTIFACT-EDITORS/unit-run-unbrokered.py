"""🧪️ `save <pid>` records the argv, directory and Cargo variables of a running Cargo; `run <file>` repeats it once without the compiler broker's wrapper, one unit at a time."""
import json,os,re,subprocess,sys
def save(pid,out):
    argv=subprocess.run(["ps","-o","command=","-p",pid],capture_output=True,text=True,check=True).stdout.strip()
    full=subprocess.run(["ps","eww","-o","command=","-p",pid],capture_output=True,text=True,check=True).stdout.strip()
    pairs=re.split(r" (?=[A-Za-z_][A-Za-z0-9_]*=)",full[len(argv):].strip())
    env=dict(p.split("=",1) for p in pairs if re.match(r"(CARGO|RUSTC|RUSTFLAGS|RUSTDOC|RUSTUP|MACOSX|SDKROOT)",p))
    cwd=[l[1:] for l in subprocess.run(["lsof","-a","-d","cwd","-Fn","-p",pid],capture_output=True,text=True).stdout.split("\n") if l.startswith("n")][0]
    head=re.match(r"(.*?/cargo) (.*)",argv);words=[head.group(1)]+re.split(r" (?=-)| (?=check$)",head.group(2))
    flat=[]
    for w in words[1:]:
        flat+=w.split(" ",1) if w.startswith("-") else [w]
    json.dump({"argv":[words[0]]+flat,"cwd":cwd,"env":env},open(out,"w"),indent=1,ensure_ascii=False)
def run(file):
    d=json.load(open(file));env={**os.environ,**d["env"],"CARGO_BUILD_JOBS":"1"}
    env.pop("RUSTC_WRAPPER",None);env.pop("CARGO_MAKEFLAGS",None)
    sys.exit(subprocess.call(["/usr/bin/time","-l"]+d["argv"],cwd=d["cwd"],env=env))
save(*sys.argv[2:4]) if sys.argv[1]=="save" else run(sys.argv[2])
