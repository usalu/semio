"""🧱️ Ends a watched carried job when one unit has waited twice for the growth of its grant (growing does not work in carried jobs, 31 December): asks its one-watched-job.py to stop, which cancels the job. Usage: stop-at-growth.py <process number of one-watched-job.py> <its output file>"""
import collections,os,re,signal,sys,time
pid,out=int(sys.argv[1]),sys.argv[2]
while True:
    time.sleep(5)
    try:os.kill(pid,0)
    except OSError:print(time.strftime("%T"),"the job has ended, no unit waited twice");sys.exit(0)
    c=collections.Counter(re.findall(r"\[admission\] unit (\S+) still waits for \d+ MB of grant growth",open(out,errors="replace").read()))
    if c and max(c.values())>=2:print(time.strftime("%T"),"waits twice:",dict(c),"| stopping",pid);os.kill(pid,signal.SIGINT);sys.exit(1)
