"""🎟️ Issues a one-job pass for one marked or lent machine and runs one command with it (the token goes only through the command's environment, it is never printed; the command takes this program's place, so a signal reaches it). A carried test gets a pass only when fenced-there.py says that it would run inside the fence. Usage, from the checkout root on the hub: python3 -I with-pass.py <machine> <minutes, 10 at most> <reason> -- <command…>"""
import os,subprocess,sys
c=sys.argv.index("--");w,minutes,reason=sys.argv[1:c];env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}
if "--action=test" in sys.argv[c+1:]:
    f=subprocess.run([sys.executable,"-I",os.path.join(os.path.dirname(os.path.abspath(__file__)),"fenced-there.py"),w],capture_output=True,text=True)
    if f.returncode:sys.exit("no pass: "+((f.stdout+f.stderr).strip() or "the fence could not be asked for")[-400:])
r=subprocess.run([os.path.expanduser("~/.local/bin/bun"),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🏃️entry/🟦️.ts","drain","pass",w,f"--for={minutes}m",f"--reason={reason}","--by=remote-cache-exec","--language=en"],capture_output=True,text=True,env=env,timeout=60)
lines=r.stdout.strip().split("\n")
if r.returncode or len(lines[-1])<32:sys.exit("no pass: "+(r.stderr or r.stdout).strip()[-300:])
print(*lines[:-1],sep="\n",flush=True);os.execvpe(sys.argv[c+1],sys.argv[c+1:],{**env,"SEMIO_DRAIN_PASS":lines[-1]})
