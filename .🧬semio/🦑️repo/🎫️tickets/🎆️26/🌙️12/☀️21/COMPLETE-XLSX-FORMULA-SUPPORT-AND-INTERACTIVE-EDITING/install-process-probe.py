"""🔎️ Sample a process tree's CPU and short command identities without environment."""
import sys,time,psutil

root=psutil.Process(int(sys.argv[1]))
items=[root,*root.children(recursive=True)]
first={p.pid:sum(p.cpu_times()[:2]) for p in items if p.is_running()}
time.sleep(5)
for p in items:
    try:
        if not p.is_running(): continue
        elapsed=sum(p.cpu_times()[:2])-first.get(p.pid,0)
        print(p.pid,p.ppid(),p.status(),round(elapsed,3),round(p.memory_info().rss/1048576), ' '.join(p.cmdline()[:5])[:350])
    except (psutil.NoSuchProcess,psutil.AccessDenied): pass
