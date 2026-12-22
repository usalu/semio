"""Bounded observations of published model and retained Hub receipts."""
import hashlib
import json
import os
from pathlib import Path
import re
import stat

HEX64=re.compile(r"^[0-9a-f]{64}$")
HEX24=re.compile(r"^[0-9a-f]{24}$")
HEX32=re.compile(r"^[0-9a-f]{32}$")
IDENTITY="semio.host-guest-contract-identity/v1"
COMPONENT="semio.plugin.component-receipt/v1"
SOURCES="semio.plugin.component-sources/v1"
RECEIPT_KEYS={"schema","pluginId","packageId","profile","target","wasmSha256","wasmBytes","semanticDescriptorSha256","toolchain","sourceTreeDigest","provenanceSha256"}
READY_KEYS={"version","pid","runId","sourceDigest","origin","binaryPath","dataRoot"}

def stamp(path):
 info=path.lstat()
 if not stat.S_ISREG(info.st_mode) or stat.S_ISLNK(info.st_mode):raise ValueError("regular file required")
 return info.st_dev,info.st_ino,info.st_size,info.st_mtime_ns,info.st_ctime_ns

def read_bounded(path,maximum,checks):
 before=stamp(path)
 if before[2]>maximum:raise ValueError("bounded file required")
 with path.open("rb") as file:
  opened=os.fstat(file.fileno())
  if (opened.st_dev,opened.st_ino,opened.st_size,opened.st_mtime_ns,opened.st_ctime_ns)!=before:raise ValueError("changed file")
  value=file.read(maximum+1)
 if len(value)!=before[2] or stamp(path)!=before:raise ValueError("changed file")
 checks.append((path,before))
 return value

def read_json(path,maximum,checks):
 data=read_bounded(path,maximum,checks)
 return json.loads(data),data

def directory(path):
 info=path.lstat()
 if not stat.S_ISDIR(info.st_mode) or stat.S_ISLNK(info.st_mode):raise ValueError("real directory required")

def valid_receipt(row,mode):
 return isinstance(row,dict) and set(row)==RECEIPT_KEYS and row["schema"]==COMPONENT and row["pluginId"]=="remodel" and row["profile"]==mode and row["target"]=="wasm32-wasip2" and isinstance(row["packageId"],str) and bool(row["packageId"]) and isinstance(row["toolchain"],str) and bool(row["toolchain"]) and type(row["wasmBytes"]) is int and row["wasmBytes"]>0 and all(isinstance(row[k],str) and HEX64.fullmatch(row[k]) for k in ("wasmSha256","semanticDescriptorSha256","sourceTreeDigest","provenanceSha256"))

def read_model(depot,mode,expected,checks):
 directory(depot)
 head,_=read_json(depot/"head.json",2048,checks)
 if not isinstance(head,dict) or set(head)!={"version","generation","previous"} or head["version"]!=1 or not isinstance(head["generation"],str) or not HEX24.fullmatch(head["generation"]) or not isinstance(head["previous"],list) or len(head["previous"])>16 or any(not isinstance(x,str) or not HEX24.fullmatch(x) for x in head["previous"]) or len(set(head["previous"]))!=len(head["previous"]) or head["generation"] in head["previous"]:raise ValueError("invalid model head")
 path=depot/head["generation"];directory(path)
 receipt,receipt_bytes=read_json(path/"🧾️receipt.json",8192,checks)
 sources,source_bytes=read_json(path/"🧾️sources.json",33554432,checks)
 contract,contract_bytes=read_json(path/"semio-host-guest-contract.json",256,checks)
 if not valid_receipt(receipt,mode) or not isinstance(sources,dict) or set(sources)!={"schema","sourceTreeDigest","rows"} or sources["schema"]!=SOURCES or sources["sourceTreeDigest"]!=receipt["sourceTreeDigest"] or not isinstance(sources["rows"],list) or not isinstance(contract,dict) or set(contract)!={"schema","digest"} or contract!={"schema":IDENTITY,"digest":expected}:raise ValueError("model binding mismatch")
 component=path/"📦️component.wasm";component_stamp=stamp(component)
 if component_stamp[2]!=receipt["wasmBytes"]:raise ValueError("model extent mismatch")
 checks.append((component,component_stamp))
 emitter=path/"emitter.json";binding=None
 if emitter.exists():binding=hashlib.sha256(read_bounded(emitter,65536,checks)).hexdigest()
 actor=path/"🌱️actor.json";image=path/"📦️actor.semio";actor_sha=None
 if actor.exists() or image.exists():
  entry,_=read_json(actor,8192,checks);facts=stamp(image)
  if not isinstance(entry,dict) or entry.get("version")!=1 or entry.get("componentSha256")!=receipt["wasmSha256"] or not isinstance(entry.get("imageSha256"),str) or not HEX64.fullmatch(entry["imageSha256"]) or entry.get("imageBytes")!=facts[2]:raise ValueError("actor binding mismatch")
  checks.append((image,facts));actor_sha=entry["imageSha256"]
 values=[hashlib.sha256(x).hexdigest() for x in (receipt_bytes,source_bytes,contract_bytes)]+[binding,actor_sha]
 generation=hashlib.sha256(json.dumps(values,separators=(",",":"),ensure_ascii=False).encode()).hexdigest()[:24]
 if generation!=head["generation"]:raise ValueError("generation binding mismatch")
 return receipt,receipt_bytes,source_bytes

def model_pair_matches_v1(prototype,browser,expected,release=None,after=None):
 try:
  if not isinstance(expected,str) or not HEX64.fullmatch(expected):return False
  prototype,browser=Path(prototype),Path(browser);checks=[];directory(browser)
  receipt,encoded,sources=read_model(prototype,"prototype",expected,checks)
  if release is not None:read_model(Path(release),"release",expected,checks)
  browser_receipt,browser_encoded=read_json(browser/"🧾️receipt.json",8192,checks)
  browser_sources=read_bounded(browser/"🧾️sources.json",33554432,checks)
  transpile,_=read_json(browser/"🧾️transpile.json",1048576,checks)
  if browser_receipt!=receipt or browser_encoded!=encoded or browser_sources!=sources or not isinstance(transpile,dict) or transpile.get("profile")!="prototype" or transpile.get("rawComponentSha256")!=receipt["wasmSha256"] or transpile.get("componentReceiptSha256")!=hashlib.sha256(encoded).hexdigest():return False
  if after is not None:after()
  return all(stamp(path)==before for path,before in checks)
 except (OSError,ValueError,TypeError,KeyError,json.JSONDecodeError):return False

def read_hub_ready_v1(log,expected,origin="http://127.0.0.1:8787"):
 try:
  if not isinstance(expected,str) or not HEX64.fullmatch(expected):return None
  path=Path(log);before=stamp(path);maximum=4194304
  with path.open("rb") as file:
   opened=os.fstat(file.fileno())
   if (opened.st_dev,opened.st_ino,opened.st_size,opened.st_mtime_ns,opened.st_ctime_ns)!=before:return None
   file.seek(max(0,before[2]-maximum));raw=file.read(maximum+1)
  if stamp(path)!=before or len(raw)>maximum:return None
  prefix=b"[dev-local-hub] owned ready "; found=None
  for line in raw.splitlines():
   if line.startswith(prefix):
    if len(line)>8192:return None
    found=json.loads(line[len(prefix):])
  if not isinstance(found,dict) or set(found)!=READY_KEYS or type(found["version"]) is not int or found["version"]!=1 or type(found["pid"]) is not int or found["pid"]<2 or not isinstance(found["runId"],str) or not HEX32.fullmatch(found["runId"]) or found["sourceDigest"]!=expected or found["origin"]!=origin:return None
  for key in ("binaryPath","dataRoot"):
   value=found[key]
   if not isinstance(value,str) or not os.path.isabs(value) or len(value.encode("utf-16-le"))//2>256 or any(ord(c)<32 or ord(c)==127 for c in value):return None
  return found if stamp(path)==before else None
 except (OSError,ValueError,TypeError,KeyError,json.JSONDecodeError):return None


def hub_ready_matches_v1(log,expected,origin="http://127.0.0.1:8787"):
 return read_hub_ready_v1(log,expected,origin) is not None

def admin_capability_path_v1(ready):
 try:
  root=Path(ready["dataRoot"]);directory(root)
  path=root/"admin-capability.json";stamp(path)
  return path
 except (OSError,ValueError,TypeError,KeyError):return None
