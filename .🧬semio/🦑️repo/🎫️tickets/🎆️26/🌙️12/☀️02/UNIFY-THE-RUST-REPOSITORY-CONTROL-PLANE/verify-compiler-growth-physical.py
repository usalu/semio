"""🧬 Exercise compiler, broker and actual marked growth together."""
import hashlib,json,os,subprocess,sys,tempfile
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=Path.cwd()
repo=G/"cs/growth-session-752ec70479a3/repo";wrapper=G/"compiler-wrapper-custody";actor=G/"capacity-lock-actor"
bun=Path("/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")
rustc=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
base={k:v for k,v in os.environ.items() if not k.startswith(("SEMIO_HOST_CAPACITY_","SEMIO_AGENT_SESSION")) and k not in {"SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY"}}
with tempfile.TemporaryDirectory(prefix="compiler-growth-",dir=G) as temp:
 work=Path(temp);gate=work/"gate";subprocess.run([actor,"--init",gate],check=True,capture_output=True)
 compiler=work/"compiler.py";compiler.write_text("#!"+sys.executable+"\nimport os,pathlib,subprocess,sys\nc=subprocess.Popen([sys.executable,'-c','import time;time.sleep(120)'])\npathlib.Path('pids.json').write_text(__import__('json').dumps([os.getpid(),c.pid]))\nos.execv(os.environ['PROOF_REAL_RUSTC'],[os.environ['PROOF_REAL_RUSTC'],*sys.argv[1:-1], 'source.fifo'])\n");compiler.chmod(0o700);os.mkfifo(work/"source.fifo");(work/"unit.rs").write_text('fn main() {}\n')
 env=dict(base,NODE_ENV="test", SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_TOOL_REPO=str(repo),SEMIO_WORKSPACE_ROOT=str(root),SEMIO_AGENT_SESSION_DIRECTORY=str(work/"sessions"),PROOF_REAL_RUSTC=str(rustc),PROOF_PYTHON=sys.executable)
 p=subprocess.run([bun,T/"verify-compiler-growth-physical.ts",wrapper,compiler,work],cwd=root,env=env,capture_output=True,timeout=60)
 assert p.returncode==0,(p.returncode,p.stdout,p.stderr[-8000:])
 result=json.loads(p.stdout);assert not list((gate/"grants").glob("*.json")) and not list((gate/"queue").glob("*.json"))
 receipt={"wrapperSha256":hashlib.sha256(wrapper.read_bytes()).hexdigest(),"repoSha256":hashlib.sha256(repo.read_bytes()).hexdigest(),"result":result,"diagnostics":p.stderr.decode(errors="replace")}
 (G/"routes/compiler-growth-physical.json").write_text(json.dumps(receipt,indent=2,ensure_ascii=False));print(json.dumps(receipt,ensure_ascii=False))
