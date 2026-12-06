"""🔌 Verify native compiler-wrapper custody when its admitted broker disconnects."""
import ctypes,hashlib,json,os,signal,socket,subprocess,sys,tempfile,time
from pathlib import Path
T=Path(__file__).resolve().parent
G=T/"🗑️generated"
wrapper=Path(sys.argv[1]).resolve()
expected=sys.argv[2]
signal_value={"int":signal.SIGINT,"term":signal.SIGTERM}[expected]
def live(pid):
 try: os.kill(pid,0); return True
 except ProcessLookupError: return False
with tempfile.TemporaryDirectory(prefix="wrapper-disconnect-",dir=G) as temp:
 work=Path(temp);os.chdir(work)
 compiler=work/"compiler.py"
 compiler.write_text("#!"+sys.executable+"\n"+"import os,pathlib,subprocess,sys,time\n"+"child=subprocess.Popen([sys.executable, '-c', 'import time;time.sleep(120)'])\n"+"pathlib.Path('pids.json').write_text(__import__('json').dumps([os.getpid(),child.pid]))\n"+"os.execv(os.environ['PROOF_REAL_RUSTC'], [os.environ['PROOF_REAL_RUSTC'], *sys.argv[1:]])\n")
 compiler.chmod(0o700)
 os.mkfifo("unit.rs")
 server=socket.socket(socket.AF_UNIX,socket.SOCK_STREAM);server.bind("broker.sock");server.listen(1);server.settimeout(15)
 env=dict(os.environ,SEMIO_BUILD_BROKER="broker.sock",SEMIO_BUILD_PASS="fixture",CARGO_PRIMARY_PACKAGE="1",CARGO_PKG_NAME="fixture",CARGO_PKG_VERSION="1.0.0",PROOF_REAL_RUSTC=str(Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"))
 for key in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB"):env.pop(key,None)
 proc=subprocess.Popen([str(wrapper),str(compiler),"--crate-name","fixture","--crate-type","bin","--emit","link","--out-dir",".","unit.rs"],cwd=work,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,start_new_session=True)
 pids=[]
 try:
  conn,_=server.accept();conn.settimeout(15);request=b""
  while b"\n" not in request:request+=conn.recv(65536)
  request=json.loads(request.split(b"\n",1)[0]);assert request["op"]=="admit",request
  conn.sendall(b'{"v":1,"op":"verdict","admitted":true}\n')
  until=time.monotonic()+15
  while not Path("pids.json").exists() and proc.poll() is None and time.monotonic()<until:time.sleep(.02)
  pids=json.loads(Path("pids.json").read_text());assert len(pids)==2 and all(live(pid) for pid in pids),pids
  lib=ctypes.CDLL("/usr/lib/libproc.dylib");buf=ctypes.create_string_buffer(4096);until=time.monotonic()+5;observed_exe=""
  while time.monotonic()<until:
   if lib.proc_pidpath(pids[0],buf,len(buf))>0:observed_exe=os.fsdecode(buf.value)
   if observed_exe.endswith("/bin/rustc"):break
   time.sleep(.02)
  assert observed_exe.endswith("/bin/rustc"),observed_exe
  proc.send_signal(signal_value)
  until=time.monotonic()+8
  while time.monotonic()<until and (proc.poll() is None or any(live(pid) for pid in pids)):time.sleep(.05)
  status=proc.poll();alive=[pid for pid in pids if live(pid)]
  observed={"wrapper":str(wrapper),"sha256":hashlib.sha256(wrapper.read_bytes()).hexdigest(),"requestPid":request.get("pid"),"wrapperPid":proc.pid,"compilerPids":pids,"compilerExecutable":observed_exe,"status":status,"aliveAfterDisconnect":alive}
  print(json.dumps(observed),flush=True)
  assert status == 128+signal_value and not alive,observed
 finally:
  if proc.poll() is None:
   try:os.killpg(proc.pid,signal.SIGKILL)
   except ProcessLookupError:pass
  for pid in pids:
   try:os.kill(pid,signal.SIGKILL)
   except ProcessLookupError:pass
  try:proc.communicate(timeout=5)
  except subprocess.TimeoutExpired:pass
  server.close()
