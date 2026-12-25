"""🧺️ Runs the fleet operations of a list (operation, tab, path) three at a time through fleet-when-fresh.sh and appends one result line each to packages/batch-results.md. Coordinator only. Usage: fleet-batch.py <list>"""
import concurrent.futures,os,pathlib,re,subprocess,sys,time
ticket=pathlib.Path(__file__).resolve().parent;root=subprocess.check_output(["git","-C",str(ticket),"rev-parse","--show-toplevel"],text=True).strip()
logs=ticket/"🗑️generated/batch";logs.mkdir(parents=True,exist_ok=True);results=ticket/"packages/batch-results.md"
environment={key:value for key,value in os.environ.items() if key!="CLAUDE_CODE_HOST_SESSION_ID"}
def run(item):
    index,(operation,path)=item;log=logs/f"{index:02}.log"
    for attempt in range(3):
        with open(log,"w") as out: code=subprocess.run(["bash",str(ticket/"fleet-when-fresh.sh"),"--on","any","--headroom=2500","--seconds=2400","--language=en",*operation.split(),path],cwd=root,env=environment,stdout=out,stderr=subprocess.STDOUT).returncode
        if code!=75: break
    text=log.read_text(errors="replace");tests=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed",text);errors=sorted(set(re.findall(r"^(error(?:\[E\d+\])?: .+)$",text,re.M)))
    failed=sorted(set(re.findall(r"^test (\S+) \.\.\. FAILED",text,re.M)))
    verdict="PASS" if code==0 else "not run" if code==75 else "FAIL"
    line=f"- {time.strftime('%H:%M')} **{verdict}** {operation} `{path.replace('✏️s/🔌️plugins/','')}` tests {tests or '-'}"+"".join(f"\n  - {entry[:220]}" for entry in [*failed[:6],*errors[:5]])
    with open(results,"a",encoding="utf8") as out: out.write(line+"\n")
    print(line,flush=True);return verdict
items=[line.split("\t") for line in open(sys.argv[1],encoding="utf8").read().splitlines() if "\t" in line]
with open(results,"a",encoding="utf8") as out: out.write(f"\n## Batch {time.strftime('%Y-%m-%d %H:%M')}, {len(items)} operations\n\n")
with concurrent.futures.ThreadPoolExecutor(3) as pool: verdicts=list(pool.map(run,enumerate(items)))
print({verdict:verdicts.count(verdict) for verdict in set(verdicts)})
