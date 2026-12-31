#!/usr/bin/env python3
"""🕵️ Why a test file of a light run ended with 137: asks the kernel's log, for the time of that file only, which reading or writing our guard refused to the ended program, and prints the path. The refusal is written by the kernel or by sandboxd, both are asked (30 December, 23:53: only the kernel was asked, and a refusal was missed). Without such a line the cause is open, and that is said too. killed-by-guard.py <folder with *.exit, *.line, *.log and booking.*> | --test"""
import glob,os,re,subprocess,sys,tempfile,time
SAID=re.compile(r"Sandbox: (\S+)\((\d+)\) deny\(\d+\) (file-read-data|file-write\S*) (/.*)$")
def refused(rows,ended):
    """The refusals of the ended programs; of all programs of that time when nobody wrote down which one ended."""
    got=[(m[1],int(m[2]),m[3],m[4]) for m in map(SAID.search,rows) if m];mine=[x for x in got if x[1] in ended]
    return list(dict.fromkeys(mine or ([] if ended else got)))
def log(start,end):
    day=lambda t:time.strftime("%Y-%m-%d %H:%M:%S",time.localtime(t))
    run=subprocess.run(["/usr/bin/log","show","--style","compact","--info","--debug","--start",day(start-1),"--end",day(end+2),"--predicate",'(processID == 0 OR process == "sandboxd") AND eventMessage CONTAINS "deny" AND eventMessage CONTAINS "file-"'],capture_output=True,text=True,errors="replace",timeout=90)
    return run.stdout.split("\n") if run.returncode==0 else None
def main(out,ask=log):
    ended={int(p) for f in glob.glob(out+"/booking.*") for p in re.findall(r"line \d+: +(\d+) Killed: 9",open(f,encoding="utf8",errors="replace").read())};lines=[]
    for f in sorted(glob.glob(out+"/*.exit")):
        if open(f).read().strip()!="137":continue
        base=f[:-5];name=(open(base+".line",encoding="utf8").readline().split() or ["?"])[-1] if os.path.exists(base+".line") else "?";stat=os.stat(base+".log")
        try:rows=ask(getattr(stat,"st_birthtime",stat.st_mtime),os.stat(f).st_mtime)
        except (OSError,subprocess.TimeoutExpired):rows=None
        if rows is None:lines.append(f"[137] {name[-90:]}: the kernel's log could not be read, cause not known");continue
        got=refused(rows,ended)
        lines+=[f"[137] {name[-90:]}: ended by our guard, {program}({pid}) {what} {path}" for program,pid,what,path in got[:4]] or [f"[137] {name[-90:]}: no refusal of a file in the system's log at that time; cause open (memory, a time limit, somebody else, or a refusal that was not written down)"]
    return lines
def test():
    row="2026-12-30 23:16:40.579 E  kernel[0:4821e27] [com.apple.sandbox.reporting:violation] Sandbox: bun(%d) deny(1) %s /Users/x/live/🟦️ a.ts"
    with tempfile.TemporaryDirectory() as d:
        for n,code in(("a","137"),("b","0")):
            for end,text in((".exit",code),(".line",f"[check] exit {code}, x/{n}.test.ts\n"),(".log","")):open(f"{d}/{n}{end}","w",encoding="utf8").write(text)
        open(d+"/booking.1","w").write("one.sh: line 4: 49789 Killed: 9   bun")
        rows=[row%(49789,"file-read-data"),row%(48998,"file-read-data"),row%(49789,"process-exec*")]
        got=main(d,lambda a,b:rows);assert len(got)==1 and "bun(49789) file-read-data /Users/x/live/🟦️ a.ts" in got[0] and "a.test.ts" in got[0],got
        sand="2026-12-30 23:51:17.088 E  sandboxd[23967:488a914] [com.apple.sandbox.reporting:violation] Sandbox: bun(49789) deny(1) file-read-data /Users/x/b.ts";assert "/Users/x/b.ts" in main(d,lambda a,b:[sand])[0]
        assert "no refusal" in main(d,lambda a,b:rows[1:])[0] and "could not be read" in main(d,lambda a,b:None)[0]
    print("passes")
if __name__=="__main__":test() if sys.argv[1:]==["--test"] else print("\n".join(main(sys.argv[1])))
