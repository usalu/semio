"""🧪 Verify real compiler exit and broker done ordering."""
import hashlib,json,os,socket,subprocess,sys,tempfile,time
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";wrapper=Path(sys.argv[1]).resolve();rustc=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
with tempfile.TemporaryDirectory(prefix="wrapper-normal-",dir=G) as temp:
 work=Path(temp);os.chdir(work)
 Path("unit.rs").write_text("fn main() {}\n")
 shim=work/"compiler.py";shim.write_text("#!"+sys.executable+"\nimport os,subprocess,sys\nc=subprocess.Popen([sys.executable, '-c', 'pass']);c.wait()\nprint('proof-stderr',file=sys.stderr,flush=True)\nos.execv(os.environ['PROOF_REAL_RUSTC'], [os.environ['PROOF_REAL_RUSTC'], *sys.argv[1:]])\n");shim.chmod(0o700)
 server=socket.socket(socket.AF_UNIX,socket.SOCK_STREAM);server.bind("broker.sock");server.listen(1);server.settimeout(15)
 env=dict(os.environ,SEMIO_BUILD_BROKER="broker.sock",SEMIO_BUILD_PASS="fixture",CARGO_PRIMARY_PACKAGE="1",CARGO_PKG_NAME="fixture",CARGO_PKG_VERSION="1.0.0",PROOF_REAL_RUSTC=str(rustc))
 proc=subprocess.Popen([str(wrapper),str(shim),"--crate-name","fixture","--crate-type","bin","--emit","link","--out-dir",".","unit.rs"],cwd=work,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 try:
  conn,_=server.accept();conn.settimeout(15);stream=conn.makefile("rb");request=json.loads(stream.readline());assert request["op"]=="admit";conn.sendall(b'{"v":1,"op":"verdict","admitted":true}\n')
  rows=[]
  while True:
   line=stream.readline()
   if not line:break
   row=json.loads(line);rows.append(row)
   if row.get("op")=="done":break
  out,err=proc.communicate(timeout=15);done=[r for r in rows if r.get("op")=="done"]
  assert proc.returncode==0 and len(done)==1 and done[0]["exit"]==0 and done[0]["peakRssBytes"]>0 and b"proof-stderr" in err and Path("fixture").exists(),(proc.returncode,rows,err)
  assert done[0]["endMs"]>=done[0]["startMs"] and done[0]["userMs"]>=0 and done[0]["sysMs"]>=0
  print(json.dumps({"sha256":hashlib.sha256(wrapper.read_bytes()).hexdigest(),"status":proc.returncode,"done":done[0],"stderrForwarded":True,"binaryExists":True}))
 finally:
  if proc.poll() is None:proc.kill();proc.communicate()
  server.close()
