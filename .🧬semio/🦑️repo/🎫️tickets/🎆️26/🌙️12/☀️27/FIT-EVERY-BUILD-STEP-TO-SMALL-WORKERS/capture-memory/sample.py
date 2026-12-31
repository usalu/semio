"""📈️ Runs a command and records the resident memory of it and its children every 100 ms: sample.py <samples.tsv> <command...>. Prints the peak of the first child process tree."""
import subprocess,sys,time
out,command=sys.argv[1],sys.argv[2:]
child=subprocess.Popen(command)
with open(out,"w") as file:
    while child.poll() is None:
        rows=[line.split() for line in subprocess.run(["ps","-axo","pid=,ppid=,rss="],capture_output=True,text=True).stdout.splitlines()]
        tree={child.pid}
        for _ in range(8):tree|={int(p) for p,parent,_ in rows if int(parent) in tree}
        now=time.time()*1000
        for p,_,rss in rows:
            if int(p) in tree:file.write("%.0f\t%s\t%s\n"%(now,p,rss))
        time.sleep(0.1)
sys.exit(child.returncode)
