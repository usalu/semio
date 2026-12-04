"""🌐 Run a Chromium reorder gate against one pinned Process publication pair."""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import socket
import subprocess
import sys
import time
from urllib.error import URLError
from urllib.request import ProxyHandler, build_opener

from browser_group_phase import grouped_phase_receipt
from renderer_evidence import MODULES as RENDERER_MODULES, verify_proof as verify_renderer_module_proof

TICKET=Path(__file__).resolve().parent
ROOT=TICKET.parents[6]
GENERATED=TICKET/"🗑️generated"
CONFIG=ROOT/"✏️s/🧑‍💻dev/🎭️variants/🏭️process/🏗️builder/🌐️vite/🟦️.ts"
IDENTITY=re.compile(r"[a-f0-9]{64} [a-f0-9]{64}")
TERMINAL=re.compile(r"[a-zA-Z0-9:._-]+ status=[0-9]+")
def text(path):
 try:return path.read_text(encoding="utf-8").strip()
 except FileNotFoundError:return ""
def publication(root,candidate):
 receipt=root/f"{candidate}.status"
 status=text(receipt)
 if not status:
  controller=text(root/f"{candidate}-controller.status")
  if not controller:return None
  status=text(receipt)
  if not status:raise ValueError("Process publisher ended before producing a pair: "+controller)
 if status!="published status=0":raise ValueError("Process publisher did not succeed: "+status)
 result={name.upper():text(root/f"{candidate}-{name}-identity.value") for name in ("process","robotic")}
 if not all(IDENTITY.fullmatch(value) for value in result.values()):raise ValueError("Exact publication identities required")
 return result
def terminals(root,candidate,viewer,group_phase=False,owner=None):
 grouped=grouped_phase_receipt(root/f"{candidate}-group.status",root/f"{owner}-controller.status" if owner else None) if group_phase else text(root/f"{candidate}-controller.status")
 result={"grouped":grouped,"viewer":text(root/f"{viewer}-controller.status")}
 if not all(result.values()):return None
 if not all(TERMINAL.fullmatch(value) for value in result.values()):raise ValueError("Invalid upstream terminal receipt")
 return result
def capture_preload(path):
 data=path.read_bytes()
 data.decode("utf-8")
 return data,hashlib.sha256(data).hexdigest()
def select_preload_after_readiness(readiness,path):
 readiness()
 return capture_preload(path)
def valid_probe(row,preload_digest):
 try:
  before=[x.strip() for x in row["before"]];after=[x.strip() for x in row["after"]]
  return row.get("preloadSha256")==preload_digest and len(before)==4 and len(set(before))==4 and after==[before[1],before[2],before[0],before[3]] and not row["errors"] and any(x.get("type")=="drop" and x.get("trusted") is True for x in row["events"])
 except (KeyError,TypeError,AttributeError):return False
def valid_renderer_proof(proof,manifest,origin="http://127.0.0.1:6022/"):
 try:
  inputs=json.loads(manifest)
  return isinstance(inputs,dict) and RENDERER_MODULES <= inputs.keys() and verify_renderer_module_proof(proof,hashlib.sha256(manifest).hexdigest(),origin)
 except (ValueError,TypeError):return False
def wait_for(operation,seconds):
 deadline=time.monotonic()+seconds
 while True:
  value=operation()
  if value is not None:return value
  if time.monotonic()>=deadline:raise TimeoutError("Required acceptance receipt did not arrive")
  time.sleep(2)
def port():
 with socket.socket() as sock:sock.bind(("127.0.0.1",0));return sock.getsockname()[1]
def invoke(args,env):return subprocess.check_output(args,cwd=ROOT,env=env,text=True,stderr=subprocess.PIPE,timeout=600).strip()
def stop(child):
 if child.poll() is None:
  try:child.terminate()
  except ProcessLookupError:pass
  try:child.wait(timeout=45)
  except subprocess.TimeoutExpired:child.kill();child.wait()
def invoke_managed(args,env,seconds):
 child=subprocess.Popen(args,cwd=ROOT,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 try:
  stdout,stderr=child.communicate(timeout=seconds)
 except BaseException:
  stop(child)
  raise
 if child.returncode:raise subprocess.CalledProcessError(child.returncode,args,output=stdout,stderr=stderr)
 return stdout.strip()
def ready(child,url,seconds):
 client=build_opener(ProxyHandler({}));deadline=time.monotonic()+seconds
 while time.monotonic()<deadline:
  if child.poll() is not None:raise RuntimeError(f"Preview exited {child.returncode}")
  try:
   with client.open(url,timeout=3) as response:
    if response.status==200:return
  except (URLError,TimeoutError):pass
  time.sleep(2)
 raise TimeoutError("Owned preview did not start")
def cancel(_signal,_frame):raise KeyboardInterrupt

def controller_arguments(words=None):
 parser=argparse.ArgumentParser(description=__doc__)
 for name in ("candidate","viewer","source_tag","tag"):parser.add_argument(name)
 parser.add_argument("--group")
 parser.add_argument("--group-phase",action="store_true")
 parser.add_argument("--wait-seconds",type=int,default=28800)
 parser.add_argument("--managed-seconds",type=int,default=10800)
 args=parser.parse_args(words)
 if args.group_phase and not args.group:parser.error("--group-phase requires --group")
 if args.group is None:args.group=args.candidate
 if args.wait_seconds<=0 or args.managed_seconds<=0 or not all(re.fullmatch(r"[a-z0-9][a-z0-9-]{0,60}",v) for v in (args.candidate,args.viewer,args.source_tag,args.tag,args.group)):parser.error("Portable tags and positive timeout required")
 return args

def main():
 args=controller_arguments()
 signal.signal(signal.SIGTERM,cancel)
 GENERATED.mkdir(exist_ok=True)
 with (GENERATED/f"{args.tag}.claim").open("x") as claim:claim.write(str(os.getpid()))
 phase="publication";result={"status":"failed","phase":phase,"candidate":args.candidate,"group":args.group,"viewer":args.viewer,"sourceTag":args.source_tag};preview=None
 try:
  identities=wait_for(lambda:publication(GENERATED,args.candidate),args.wait_seconds)
  env=os.environ|{"SEMIO_LANGUAGE":"en","PROCESS_ACCEPTANCE_SOURCE_TAG":args.source_tag,**{f"EXPECTED_{k}_IDENTITY":v for k,v in identities.items()}}
  source=json.loads((GENERATED/f"acceptance-source-{args.source_tag}.json").read_text())
  digest=source.get("digest","")
  if source.get("consistent") is not True or source.get("liveRoot")!=str(ROOT) or not re.fullmatch(r"sha256:[a-f0-9]{64}",digest):raise ValueError("Exact held source receipt required")
  for name,id in (("PROCESS","process"),("ROBOTIC","process-extension-robotic")):
   got=invoke(["repo","tools","exec","--light","bun","--",str(TICKET/"publish-hub.ts"),id,"--verify","--with-provenance"],env)
   if got!=identities[name]:raise ValueError("Source-bound component identity changed")
  manifest_path=GENERATED/f"{args.candidate}-renderer-inputs.json"
  manifest=manifest_path.read_bytes() if manifest_path.exists() else None
  env.pop("PROCESS_RENDERER_PROOF_MANIFEST",None)
  if manifest is not None:env["PROCESS_RENDERER_PROOF_MANIFEST"]=str(manifest_path)
  env.update(PROCESS_SOURCE_DIGEST=digest)
  result.update(sourceDigest=digest,identities=identities);phase="serial-wait"
  def readiness():
   result["upstream"]=wait_for(lambda:terminals(GENERATED,args.group,args.viewer,args.group_phase,args.candidate),args.wait_seconds)
  preload_bytes,preload_digest=select_preload_after_readiness(readiness,TICKET/"actions-preload.js")
  env.update(PROCESS_PRELOAD_BASE64=base64.b64encode(preload_bytes).decode("ascii"),PROCESS_PRELOAD_SHA256=preload_digest)
  result.update(preloadSha256=preload_digest)
  if publication(GENERATED,args.candidate)!=identities:raise ValueError("Publisher identity changed")
  chosen=port();url=f"http://127.0.0.1:{chosen}/"
  env.update(SEMIO_PLUGIN="process3d",SEMIO_RENDERER="react",SEMIO_BUILD_MODE="prototype",VITE_SEMIO_PLUGIN="process3d",VITE_SEMIO_RENDERER="react",S_OS_PORT=str(chosen),PROCESS_URL=url,SEMIO_VITE_CACHE_DIRECTORY=str(ROOT/".cache/b/p/m/vite/state"/(args.tag+"-preview")),SEMIO_SCHEDULER_DIRECTORY=str(GENERATED/(args.tag+"-scheduler")))
  bun=invoke(["repo","tools","exec","--light","bun","--","-p","process.execPath"],env)
  phase="preview"
  with (GENERATED/f"{args.tag}-preview.log").open("xb") as log:
   preview=subprocess.Popen(["repo","capacity","run","--memory=1200","--cpu=1","--",bun,"node_modules/vite/bin/vite.js","--mode","prototype","--config",str(CONFIG),"--configLoader","native","--host","127.0.0.1","--port",str(chosen),"--strictPort"],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
   ready(preview,url,args.managed_seconds)
   phase="before"
   def verify():
    if preview.poll() is not None:raise RuntimeError("Preview exited")
    invoke(["repo","tools","exec","--light","bun","--",str(TICKET/"verify-chromium-publication.ts")],env)
    invoke(["repo","tools","exec","--light","bun","--",str(TICKET/"activate-published-process.ts"),"--verify"],env)
    if publication(GENERATED,args.candidate)!=identities:raise ValueError("Publisher identity changed")
   verify();phase="chromium"
   output=invoke_managed(["repo","capacity","run","--memory=1800","--cpu=1","--",bun,str(TICKET/"chromium-timeline-acceptance.ts")],env,args.managed_seconds)
   row=json.loads(output.splitlines()[-1])
   if not valid_probe(row,preload_digest):raise ValueError("Chromium reorder evidence failed")
   if manifest is not None and (manifest_path.read_bytes()!=manifest or not valid_renderer_proof(row.get("rendererProof"),manifest,url)):raise ValueError("Chromium renderer proof failed")
   phase="after";verify();result.update(status="passed",phase="complete",probe=row)
 except BaseException as error:
  result["error"]=str(error) or error.__class__.__name__
  raise
 finally:
  if preview:stop(preview)
  if result["status"]!="passed":result["phase"]=phase
  temp=GENERATED/f"{args.tag}-report.json.tmp";temp.write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n");temp.replace(GENERATED/f"{args.tag}-report.json")
  (GENERATED/f"{args.tag}-controller.status").write_text(f"{result['phase']} status={0 if result['status']=='passed' else 1}\n")
 return 0
if __name__=="__main__":
 try:sys.exit(main())
 except (Exception,KeyboardInterrupt) as error:print(f"Chromium acceptance failed: {error}",file=sys.stderr);sys.exit(1)
