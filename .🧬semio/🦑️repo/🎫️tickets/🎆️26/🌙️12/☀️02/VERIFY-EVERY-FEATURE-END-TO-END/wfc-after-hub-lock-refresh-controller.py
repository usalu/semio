from pathlib import Path
import ctypes
from datetime import datetime
import hashlib
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import time
from wfc_runner_command import wfc_runner_command

root=Path(__file__).resolve().parent
generated=root/"🗑️generated"
cargo_id,cargo_start=73556,1796380550642
wrapper_id,wrapper_start=62876,1796380531007
fem_log=generated/"fem-native-component-after-hub-lock-refresh.log"
build_leaf="wfc-after-hub-lock-refresh-fresh.log"
browser_log=generated/"wfc-after-hub-lock-refresh-bitmap-browser.log"
raw=Path("G:/t/cwfg/target/wasm32-wasip2/prototype/semio_hub_wfc_component.wasm")
emitter=Path("C:/t/desc/release/semio-plugin-describe.exe")
old_digest="61a9c3003167c33c26c74c20a006b47aa05585d70e7bedcc67d87151ce608c38"
emitter_digest="7dd7e90af4286ccfda6ef3b7897e9e50f2691eb4d1ff9d5f01ea363f62662714"
port=6282

def processes():
 command="Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,CreationDate,Name,CommandLine | ConvertTo-Json -Compress"
 value=json.loads(subprocess.check_output(["pwsh","-NoProfile","-Command",command],encoding="utf-8-sig"))
 return value if isinstance(value,list) else [value]

kernel=ctypes.WinDLL("kernel32",use_last_error=True)
kernel.OpenProcess.argtypes=[ctypes.c_ulong,ctypes.c_int,ctypes.c_ulong]
kernel.OpenProcess.restype=ctypes.c_void_p
kernel.WaitForSingleObject.argtypes=[ctypes.c_void_p,ctypes.c_ulong]
kernel.GetExitCodeProcess.argtypes=[ctypes.c_void_p,ctypes.POINTER(ctypes.c_ulong)]
kernel.CloseHandle.argtypes=[ctypes.c_void_p]
def acquire(pid,started,name,words):
 handle=kernel.OpenProcess(0x00101000,False,pid)
 row=next((x for x in processes() if x["ProcessId"]==pid),None)
 if not handle or not row or row["Name"].lower()!=name or int(datetime.fromisoformat(row["CreationDate"]).timestamp()*1000)!=started or any(word not in (row["CommandLine"] or "") for word in words):
  raise RuntimeError("The exact recorded FEM owner is unavailable or changed")
 return handle
def wait(handle,label):
 if kernel.WaitForSingleObject(handle,0xffffffff)!=0: raise RuntimeError(label+" wait failed")
 code=ctypes.c_ulong()
 if not kernel.GetExitCodeProcess(handle,ctypes.byref(code)): raise OSError(ctypes.get_last_error(),label)
 kernel.CloseHandle(handle)
 print(label+" exit "+str(code.value),flush=True)
 if code.value: raise RuntimeError(label+" failed")
cargo=acquire(cargo_id,cargo_start,"cargo.exe",["semio-hub-fem-component","--offline","--locked","wasm32-wasip2"])
wrapper=acquire(wrapper_id,wrapper_start,"pwsh.exe",["fem-resume-after-retired-archive.ps1",fem_log.name])
print(f"Waiting for FEM cargo {cargo_id}/{cargo_start} and wrapper {wrapper_id}/{wrapper_start}",flush=True)
wait(cargo,"FEM cargo")
wait(wrapper,"FEM wrapper")
b=fem_log.read_bytes()
text=b.decode("utf-16",errors="replace") if b.startswith((b"\xff\xfe",b"\xfe\xff")) else b.decode("utf-8-sig",errors="replace")
text=text.replace("\r","")
if not re.search(r"Finished .*prototype.* profile",text) or re.search(r"(?m)^error(?:\[E\d+\])?:",text):
 raise RuntimeError("FEM log does not prove a clean prototype completion")
fem_raw=Path("G:/t/cwfg/target/wasm32-wasip2/prototype/semio_hub_fem_component.wasm")
before=fem_raw.stat()
if before.st_size==0 or before.st_mtime_ns<cargo_start*1000000: raise RuntimeError("FEM component is not fresh for the verified cargo run")
with fem_raw.open("rb") as stream: fem_digest=hashlib.file_digest(stream,"sha256").hexdigest()
after=fem_raw.stat()
if (before.st_size,before.st_mtime_ns)!=(after.st_size,after.st_mtime_ns): raise RuntimeError("FEM component changed while hashing")
print("Fresh FEM component SHA-256 "+fem_digest+" bytes "+str(after.st_size),flush=True)
time.sleep(2)
busy=[p for p in processes() if p["Name"].lower() in ("rustc.exe","cargo.exe") and ("g:\\t\\cwfg\\" in (p.get("CommandLine") or "").lower() or "semio-hub-wfc-component" in (p.get("CommandLine") or ""))]
if busy: raise RuntimeError("Potential warm lane compiler owner remains: "+repr([(p["ProcessId"],p["Name"]) for p in busy]))
free=shutil.disk_usage("G:/").free
if free<15*1024**3: raise RuntimeError("Warm lane has less than 15 GiB free: "+str(free))
if (generated/build_leaf).exists() or browser_log.exists(): raise RuntimeError("Fresh logs already exist")
print("FEM completion verified; G free bytes "+str(free),flush=True)
build=subprocess.run(wfc_runner_command(root/"wfc-work-grant-build.ps1",build_leaf))
print("WFC build exit "+str(build.returncode),flush=True)
if build.returncode: sys.exit(build.returncode)
def digest(path):
 with path.open("rb") as f: return hashlib.file_digest(f,"sha256").hexdigest()
raw_digest=digest(raw)
if raw_digest==old_digest: raise RuntimeError("WFC component did not change")
if digest(emitter)!=emitter_digest: raise RuntimeError("Descriptor emitter changed")
probe=socket.socket()
try: probe.bind(("127.0.0.1",port))
finally: probe.close()
environment=os.environ.copy()
environment.update({"WFC_DESCRIPTOR_EMITTER":str(emitter),"WFC_DESCRIPTOR_EMITTER_SHA256":emitter_digest,"WFC_AUTHORED_CANCEL":"1","WFC_AUTHORED_RESTART":"1","WFC_AUTHORED_COMPLETE_RESTART":"1"})
stage="wfc-after-fem-"+raw_digest[:10]
command=["repo","tools","exec","--light","bun","--",str(root/"wfc-verified-browser-probe.mjs"),str(raw),raw_digest,stage,str(port),"bitmap","","authored"]
print("WFC raw SHA-256 "+raw_digest+"; Bitmap port "+str(port),flush=True)
with browser_log.open("wb") as stream:
 result=subprocess.run(command,env=environment,stdout=stream,stderr=subprocess.STDOUT)
print("Bitmap browser exit "+str(result.returncode)+" log "+str(browser_log),flush=True)
sys.exit(result.returncode)
