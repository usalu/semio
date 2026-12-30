"""📈 One row a minute until <HH:MM>: footprint and processor time of fseventsd, files the system wrote (its own page and create counters are root's, so: open streams it reports), swap in use. Reads only the system's counters; costs one `top` line a minute. usage: fseventsd-curve.py <HH:MM> <file>"""
import re,subprocess,sys,time
end,out=sys.argv[1],sys.argv[2];run=lambda *a:subprocess.run(a,capture_output=True,text=True,timeout=50).stdout
with open(out,"a") as f:
    while time.strftime("%H:%M")<end:
        try:
            pid=run("pgrep","-x","fseventsd").split()[0];row=run("top","-l","1","-pid",pid,"-stats","pid,mem,cmprs,time,ports").strip().split("\n")[-1].split();swap=re.search(r"used = ([\d.]+)M",run("sysctl","-n","vm.swapusage")).group(1)
            f.write("\t".join([time.strftime("%H:%M:%S"),*row,"swap",swap])+"\n");f.flush()
        except Exception as e:f.write(time.strftime("%H:%M:%S")+"\t"+repr(e)[:80]+"\n");f.flush()
        time.sleep(60)
