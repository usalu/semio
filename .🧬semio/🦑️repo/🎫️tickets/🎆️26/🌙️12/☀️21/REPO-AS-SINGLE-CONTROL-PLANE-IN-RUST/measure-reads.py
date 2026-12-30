import os,signal,statistics,subprocess,sys,time
binary=sys.argv[1] if len(sys.argv)>1 else "repo"
commands=[line.split() for line in """--version
--help
run-record show 0
limits 🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🦀️.rs
graph --graph-policy=current
show projects --graph-policy=current
show project semio-framework-repo-cli --graph-policy=current
show targets --graph-policy=current
inputs semio-framework-repo-cli:build --graph-policy=current
tools list
tools verify
preflight
cache status
remote-cache status
remote-cache evidence
capacity status
leases status
fleet status
fleet hostname
fleet broken
fleet why-not-ready
fleet mesh status
scheduler status
doctor
session list
session status
claim list
claim who README.md
serve status
serve list
service host status
remote-execution status
bench list
conformance list
incremental list
concurrency list
land status
land baseline --list""".splitlines()]
only=sys.argv[2:]
environment={**os.environ,"SEMIO_LANGUAGE":"en"}
def once(command):
    start=time.perf_counter()
    child=subprocess.Popen([binary,*command],env=environment,stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,start_new_session=True)
    try:
        output=child.communicate(timeout=5)[0]
        code=child.returncode
    except subprocess.TimeoutExpired:
        os.killpg(child.pid,signal.SIGKILL)
        output=child.communicate()[0]
        code="timeout"
    return (time.perf_counter()-start)*1000,code,output
import resource
for command in commands:
    if only and not any(" ".join(command).startswith(prefix) for prefix in only): continue
    times,cpu,codes=[],[],set()
    for _ in range(4):
        before=resource.getrusage(resource.RUSAGE_CHILDREN)
        milliseconds,code,output=once(command)
        after=resource.getrusage(resource.RUSAGE_CHILDREN)
        times.append(milliseconds); codes.add(str(code))
        cpu.append((after.ru_utime+after.ru_stime-before.ru_utime-before.ru_stime)*1000)
    first=(output.decode(errors="replace").strip().splitlines() or [""])[0][:110]
    print(f"{' '.join(command)[:44]:44} median {statistics.median(times):7.0f} max {max(times):7.0f} cpu {statistics.median(cpu):6.0f} exit {','.join(sorted(codes))} | {first}",flush=True)
