import hashlib,os,re,subprocess,sys,time
from pathlib import Path
ticket,root=Path(sys.argv[1]),Path.cwd()
g=ticket/"🗑️generated"
name,native=sys.argv[2:4]
if any(re.fullmatch(r"[a-z0-9-]{1,72}", value) is None for value in (name,native)):
 sys.exit("Finite Structural and native verification run names are required")
os_sdk=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
norm=Path("✏️s/🔌️plugins/📕️norm")
paths=[
 os_sdk/"📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs",
 os_sdk/"📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs",
 os_sdk/"🪟️window/🎚️config/🎟️capture/🦀️.rs",
 os_sdk/"🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs",
 os_sdk/"🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs",
 norm/"🪟️results/🎚️config/🦀️.rs",
 Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🌳️value/🔢️array/🦀️.rs"),
 Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🌳️value/👥️tuple/🦀️.rs"),
 Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/📦️packages/🦀️rust/Cargo.toml"),
 norm/"📇️registry/🧬️contract/🖥️app-surface/🏭️command-and-tool-job-macros/🦀️.rs",
]
def hashes(checkout):
 return {path:hashlib.sha256((checkout/path).read_bytes()).hexdigest() for path in paths}
expected=hashes(root)
assert all("retained_window_config_target" in (root/path).read_text() for path in (paths[0],paths[1],paths[3],paths[4],paths[-1]))
if native=="-":
 print("Building the guest independently of the focused native tests.",flush=True)
else:
 native_pid=int((g/(native+".pid")).read_text())
 print("Waiting for the focused native authority tests:",native_pid,flush=True)
 while True:
  data=(g/(native+".log")).read_text(errors="replace")
  verdict=re.search(r"^\[verification\] focused window authority native exit=(\d+)$",data,re.M)
  if verdict is not None: break
  try: os.kill(native_pid,0)
  except ProcessLookupError: sys.exit("Focused native authority tests finished without a verdict")
  time.sleep(10)
 if verdict[1] not in ("0","124"): sys.exit("Focused native window authority tests exited "+verdict[1])
 if verdict[1]=="124": print("Focused native tests timed out. Structural production build remains the next compile check.",flush=True)
assert hashes(root)==expected,"The inspected window-authority source changed before its release build"
env=dict(os.environ,SEMIO_BUILD_MODE="release",SEMIO_OFFLOAD="finals",SEMIO_UNIT_CACHE_REMOTE="off",SEMIO_COMPILER_PARALLELISM="1",NATIVE_EXEC_TARGET="workspace:components")
args=["repo","capacity","run","--memory=2304","--cpu=1","--","repo",str(ticket/"native-exec.ts"),str(root),"./📜️script.ts","components","describe","norm-eurocode-structural","--profile","release","--facet","browser","--minimum-lane-free",str(20*1024**3)]
output=g/(name+"-component-build.log")
print("Building the corrected Structural release from a new managed source cut",flush=True)
with output.open("xb") as log:
 code=subprocess.run(args,env=env,stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT).returncode
 log.write(f"\n[verification] component batch exit={code}\n".encode())
print("Structural release exit",code,flush=True)
if code!=0: sys.exit(code)
with output.open() as log:
 source_attestations=[match[1] for line in log if (match:=re.fullmatch(r"\[snapshot\] source root (.*) digest [a-f0-9]{64}",line.strip()))]
assert source_attestations,"The corrected Structural build did not attest a source checkout"
source=Path(source_attestations[-1]).resolve()
assert source.parent==(root/".cache/s").resolve() and hashes(source)==expected,"The produced checkout differs from the inspected authority sources"
print("Authenticating the scoped Play replay against",source,flush=True)
replay_env=dict(env,SEMIO_OFFLOAD="never",NORM_PLAY_REPLAY_PROFILE="release",NORM_PLAY_REPLAY_COHORT="structural",NORM_PLAY_REPLAY_JOINT="1",NORM_PLAY_REPLAY_LOG=name)
code=subprocess.run(["repo",str(ticket/"verify-norm-replay-workflow.ts"),str(source),"browser","en1992","en1994"],env=replay_env,stdin=subprocess.DEVNULL).returncode
print("[verification] scoped Structural Play replay exit="+str(code),flush=True)
if code!=0: sys.exit(code)
env.pop("NORM_ACCEPTANCE_PRESTARTED_LEAN",None)
code=subprocess.run([sys.executable,str(ticket/"run-norm-cohort-acceptance.py"),str(ticket),name,name+"-full"],env=env,stdin=subprocess.DEVNULL).returncode
print("Full authority cohort coordinator exit",code,flush=True)
sys.exit(code)
