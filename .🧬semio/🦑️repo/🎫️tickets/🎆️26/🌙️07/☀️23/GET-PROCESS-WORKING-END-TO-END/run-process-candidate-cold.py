"""🔐 Prove cold Process laws against the exact tagged published component."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time

from native_libtest_output import passed_libtest_names

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"
PUBLISHED = ROOT / ".cache/b/p/m/browser/prototype/modules/🏭️process"
WASM = GENERATED / "modwork/process/semio_hub_process_component.wasm"
LAWS = ("genuine_process_component_accepts_the_exact_canonical_cold_pair", "genuine_process_component_rejects_stale_cold_authority")
HEX = re.compile(r"[a-f0-9]{64}\Z")
TAG = re.compile(r"[a-z0-9][a-z0-9-]{0,60}\Z")


def custody_matches(row, expected):
 return (row.get("status") == "published status=0" and row.get("source") == expected["source"] and
         row.get("provenance") == expected["provenance"] and
         all(row.get(k) == expected["wasm"] for k in ("receiptWasm", "wasm", "stagedWasm")) and
         all(row.get(k) == expected["descriptor"] for k in ("receiptDescriptor", "descriptor")))


def exact_law_snapshot(output):
 names = passed_libtest_names(output)
 snapshots = re.findall(r"(?m)^Result is bound to source snapshot sha256:([a-f0-9]{12,64}) \(root\)\.[ \t]*$", output)
 starts = re.findall(r"(?m)^running (\d+) tests?[ \t]*$", output)
 terminals = re.findall(r"(?m)^test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored;", output)
 count = str(len(LAWS))
 if sorted(names) == sorted(LAWS) and len(snapshots) == 1 and starts == [count] and terminals == [("ok",count,"0","0")]:
  return snapshots[0]
 return None


def sha_file(path):
 if path.is_symlink() or not path.is_file(): raise ValueError(f"Expected a regular file: {path}")
 h = hashlib.sha256()
 with path.open("rb") as f:
  for chunk in iter(lambda: f.read(1024 * 1024), b""): h.update(chunk)
 return h.hexdigest()


def identity(tag):
 status = GENERATED / f"{tag}.status"
 if not status.exists(): return None
 terminal = status.read_text().strip()
 if not terminal: return None
 if terminal != "published status=0": raise ValueError("Publication failed: " + terminal)
 values = {}
 for name in ("process", "robotic"):
  path = GENERATED / f"{tag}-{name}-identity.value"
  if not path.exists(): raise ValueError("Successful publication omitted component identity")
  parts = path.read_text().strip().split(" ")
  if len(parts) != 2 or not all(HEX.fullmatch(part) for part in parts): raise ValueError("Invalid publication identity")
  values[name] = parts
 return values


def wait_for_publication(tag, seconds):
 deadline = time.monotonic() + seconds
 while True:
  found = identity(tag)
  if found is not None: return found
  terminal = GENERATED / f"{tag}-controller.status"
  if terminal.exists():
   outcome = terminal.read_text().strip()
   if outcome:
    found = identity(tag)
    if found is not None: return found
    raise ValueError(f"Publication controller terminated before publication: {outcome}")
  if time.monotonic() >= deadline: raise TimeoutError("Publication receipt deadline")
  time.sleep(2)


def source_digest(tag):
 source = json.loads((GENERATED / f"acceptance-source-{tag}.json").read_text())
 digest = source.get("digest", "")
 if source.get("consistent") is not True or source.get("liveRoot") != str(ROOT) or not re.fullmatch(r"sha256:[a-f0-9]{64}", digest): raise ValueError("Invalid held source receipt")
 return digest


def receipt():
 value = json.loads((PUBLISHED / "🧾️receipt.json").read_text())
 if value.get("schema") != "semio.plugin.component-receipt/v1" or value.get("pluginId") != "process" or value.get("packageId") != "semio:process" or value.get("target") != "wasm32-wasip2" or value.get("profile") != "prototype": raise ValueError("Unexpected Process component receipt")
 if not all(HEX.fullmatch(value.get(k, "")) for k in ("wasmSha256", "provenanceSha256", "semanticDescriptorSha256")): raise ValueError("Invalid receipt digest")
 if not isinstance(value.get("wasmBytes"), int) or value["wasmBytes"] <= 0: raise ValueError("Invalid receipt byte count")
 return value


def verify(tag, source_tag, identities, expected, staged, env):
 if identity(tag) != identities: raise ValueError("Publication identity changed")
 if source_digest(source_tag) != expected["source"]: raise ValueError("Source identity changed")
 before = receipt()
 if before["wasmBytes"] != WASM.stat().st_size or before["wasmBytes"] != staged.stat().st_size: raise ValueError("Component length changed")
 row = {"status":"published status=0", "source":source_digest(source_tag), "provenance":before["provenanceSha256"], "receiptWasm":before["wasmSha256"], "wasm":sha_file(WASM), "stagedWasm":sha_file(staged), "receiptDescriptor":before["semanticDescriptorSha256"], "descriptor":sha_file(PUBLISHED / "🛂️.descriptor.semio")}
 if not custody_matches(row, expected): raise ValueError("Process candidate custody changed")
 subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(TICKET / "verify-chromium-publication.ts")], cwd=ROOT, env=env, check=True, timeout=600, stdout=subprocess.DEVNULL)
 if receipt() != before or identity(tag) != identities: raise ValueError("Publication changed while verifying bundle")
 return row


def cancel(_signal, _frame): raise KeyboardInterrupt


def run_laws(env, log, timeout):
 command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--locked", "--manifest-path", str(ROOT / "🌎️hub/Cargo.toml"), "--package", "semio-hub-process", "--test", "component_cold_process_patch", "--", "--ignored", "--nocapture", "genuine_process_component_"]
 with log.open("xb") as output:
  child = subprocess.Popen(command, cwd=ROOT, env=env | {"SEMIO_SOURCE_SNAPSHOT_FRESH":"1", "RUST_TEST_THREADS":"1", "SEMIO_CARGO_RUNTIME_INPUTS":"SEMIO_PROCESS_COMPONENT_WASM,SEMIO_PROCESS_COMPONENT_SHA256,SEMIO_PROCESS_DESCRIPTOR_SHA256"}, stdout=output, stderr=subprocess.STDOUT)
  try:
   status = child.wait(timeout=timeout)
  except BaseException:
   child.terminate()
   try: child.wait(timeout=30)
   except subprocess.TimeoutExpired: child.kill(); child.wait()
   raise
 text = log.read_text(encoding="utf-8", errors="replace")
 snapshot = exact_law_snapshot(text)
 if status != 0 or snapshot is None: raise ValueError(f"Exact Process cold laws lack a passing source-bound verdict: status={status}, log={log}")
 return snapshot


def main():
 parser = argparse.ArgumentParser(description=__doc__)
 parser.add_argument("--candidate", required=True)
 parser.add_argument("--source-tag", required=True)
 parser.add_argument("--tag", required=True)
 parser.add_argument("--wait-seconds", type=int, default=28800)
 parser.add_argument("--law-seconds", type=int, default=3600)
 args = parser.parse_args()
 if any(not TAG.fullmatch(v) for v in (args.candidate, args.source_tag, args.tag)) or min(args.wait_seconds,args.law_seconds) <= 0: parser.error("Portable tags and positive timeouts required")
 GENERATED.mkdir(exist_ok=True)
 with (GENERATED / f"{args.tag}.claim").open("x") as claim: claim.write(str(os.getpid()))
 signal.signal(signal.SIGTERM, cancel)
 phase = "publication"
 result = {"status":"failed", "candidate":args.candidate, "sourceTag":args.source_tag, "phase":phase, "laws":[]}
 try:
  identities = wait_for_publication(args.candidate, args.wait_seconds)
  source = source_digest(args.source_tag)
  current = receipt()
  if [current["wasmSha256"], current["provenanceSha256"]] != identities["process"]: raise ValueError("Published Process receipt differs from terminal identity")
  expected = {"source":source, "wasm":identities["process"][0], "provenance":identities["process"][1], "descriptor":current["semanticDescriptorSha256"]}
  env = os.environ | {"SEMIO_LANGUAGE":"en", "PROCESS_SOURCE_DIGEST":source, "EXPECTED_PROCESS_IDENTITY":" ".join(identities["process"]), "EXPECTED_ROBOTIC_IDENTITY":" ".join(identities["robotic"]), "SEMIO_PROCESS_COMPONENT_SHA256":expected["wasm"], "SEMIO_PROCESS_DESCRIPTOR_SHA256":expected["descriptor"]}
  env.setdefault("RUST_MIN_STACK", "268435456")
  phase = "stage"
  with tempfile.TemporaryDirectory(prefix=args.tag + "-", dir=GENERATED) as directory:
   staged = Path(directory) / "component.wasm"
   with WASM.open("rb") as src, staged.open("xb") as dst: shutil.copyfileobj(src, dst, 1024 * 1024)
   staged.chmod(0o400)
   env["SEMIO_PROCESS_COMPONENT_WASM"] = str(staged)
   phase = "before"
   verify(args.candidate,args.source_tag,identities,expected,staged,env)
   phase = "cold-laws"
   print("Running both Process candidate laws on one managed snapshot", flush=True)
   native_snapshot = run_laws(env, GENERATED / f"{args.tag}-native.log", args.law_seconds)
   verify(args.candidate,args.source_tag,identities,expected,staged,env)
   result.update(laws=list(LAWS), nativeSourceSnapshot=native_snapshot)
   phase = "complete"
   result.update(status="passed", phase=phase, sourceDigest=source, wasmSha256=expected["wasm"], descriptorSha256=expected["descriptor"], provenanceSha256=expected["provenance"], exactCount=len(result["laws"]))
 except BaseException as error:
  result.update(phase=phase, error=str(error) or error.__class__.__name__)
  raise
 finally:
  tmp = GENERATED / f"{args.tag}-report.json.tmp"
  tmp.write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n")
  tmp.replace(GENERATED / f"{args.tag}-report.json")
  (GENERATED / f"{args.tag}-controller.status").write_text(f"{phase} status={0 if result['status']=='passed' else 1}\n")
 return 0

if __name__ == "__main__":
 try: sys.exit(main())
 except (Exception, KeyboardInterrupt) as error: print(f"Process candidate cold proof failed: {error}", file=sys.stderr); sys.exit(1)
