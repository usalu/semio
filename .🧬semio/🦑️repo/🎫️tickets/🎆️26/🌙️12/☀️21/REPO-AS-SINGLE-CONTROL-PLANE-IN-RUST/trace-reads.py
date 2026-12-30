import os,signal,subprocess,sys,threading,time,re
environment={**os.environ,"SEMIO_LANGUAGE":"en"}
for text in sys.argv[1:]:
    start=time.perf_counter()
    child=subprocess.Popen(["repo",*text.split()],env=environment,stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,start_new_session=True)
    lines=[]
    def read():
        for line in child.stdout: lines.append((round((time.perf_counter()-start)*1000),line.decode(errors="replace").rstrip()[:130]))
    reader=threading.Thread(target=read);reader.start()
    seen={}
    while child.poll() is None and time.perf_counter()-start<5:
        for row in subprocess.run(["ps","-axo","pid=,pgid=,time=,command="],capture_output=True,text=True,errors="replace").stdout.splitlines():
            fields=row.split(None,3)
            if len(fields)==4 and fields[1]==str(child.pid):
                key=(fields[0],fields[3])
                first=seen.get(key,(round((time.perf_counter()-start)*1000),))[0]
                seen[key]=(first,round((time.perf_counter()-start)*1000),fields[2])
        time.sleep(0.03)
    try: os.killpg(child.pid,signal.SIGKILL)
    except ProcessLookupError: pass
    child.wait();reader.join(3)
    print(f"=== {text}: {round((time.perf_counter()-start)*1000)} ms exit {child.returncode}")
    for (pid,command),(first,last,cpu) in sorted(seen.items(),key=lambda item:item[1][0]):
        words=command.split(" ")
        print(f"  proc {first:5}-{last:5} cpu {cpu} {os.path.basename(words[0])} {' '.join(os.path.basename(w) for w in words[1:])[:110]}")
    for at,line in [l for l in lines if not l[1].startswith(("Lauf","Run "))][:8]: print(f"  out {at:5} {line}")
