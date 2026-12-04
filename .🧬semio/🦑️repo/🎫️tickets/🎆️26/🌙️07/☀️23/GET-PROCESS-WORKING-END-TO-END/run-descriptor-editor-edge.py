"""🧾 Run one exact managed native component descriptor freshness gate."""
import argparse
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
from native_libtest_output import normalize_libtest_output, passed_libtest_names

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"
COMPONENTS = {"process": ("🏭️process", "semio-hub-process-component"), "demonstrator": ("🎪️demonstrator", "semio-hub-demonstrator-component")}


def named_result(text):
 normalized = normalize_libtest_output(text)
 section = (r"(?m)^running 1 test[ \t]*\r?\n(?:[ \t]*\r?\n)*test descriptor_is_fresh \.\.\. ok[ \t]*\r?\n"
            r"(?:[ \t]*\r?\n)*test result: ok\. 1 passed; 0 failed; 0 ignored;(?: 0 measured; 0 filtered out(?:; finished in [0-9]+(?:\.[0-9]+)?s)?)?[ \t]*\r?$")
 return (len(re.findall(r"(?m)^running [0-9]+ tests?[ \t]*\r?$", normalized)) == 1 and
         len(re.findall(r"(?m)^test (?!result:)[^\r\n]*", normalized)) == 1 and
         len(re.findall(r"(?m)^test result:[^\r\n]*", normalized)) == 1 and
         passed_libtest_names(text) == ["descriptor_is_fresh"] and len(re.findall(section, normalized)) == 1)


FALLBACK_NOTICE = "the command runs on the live tree"


def live_fallback(text):
 return FALLBACK_NOTICE in text


def finish_result(text, code):
 sources = re.findall(r"(?m)^Result is bound to source snapshot sha256:([a-f0-9]+)(?: \(root\)\.)?[ \t]*\r?$", text)
 named = int(named_result(text))
 valid = code == 0 and named == 1 and len(sources) == 1 and text.count("Result is bound to source snapshot") == 1 and not live_fallback(text)
 return {"exit":code, "namedTests":named, "sources":sources, "valid":valid}


def verify_existing(output):
 status_file, log_file = output / "status.json", output / "tool.log"
 original_bytes = status_file.read_bytes()
 original = json.loads(original_bytes)
 before = log_file.stat()
 text = log_file.read_text(encoding="utf-8", errors="replace")
 after = log_file.stat()
 code = original.get("exit")
 result = finish_result(text, code if type(code) is int else 1)
 result["valid"] = (result["valid"] and original.get("sources") == result["sources"] and
                    status_file.read_bytes() == original_bytes and
                    (before.st_size, before.st_mtime_ns) == (after.st_size, after.st_mtime_ns))
 return result


def cancel(_signal, _frame): raise KeyboardInterrupt


def run_freshness_child(command, env, output):
 path = output / "tool.log"
 with path.open("xb") as log:
  child = subprocess.Popen(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
  (output / "repo.pid").write_text(str(child.pid) + "\n")
  try:
   with path.open(encoding="utf-8", errors="replace") as observations:
    tail = ""
    while True:
     try:
      return child.wait(timeout=2)
     except subprocess.TimeoutExpired:
      seen = tail + observations.read()
      if live_fallback(seen): raise RuntimeError("Live source fallback refused")
      tail = seen[1-len(FALLBACK_NOTICE):]
  except BaseException:
   child.terminate()
   try: child.wait(timeout=30)
   except subprocess.TimeoutExpired: child.kill(); child.wait()
   raise


def run_freshness_attempts(command, env, output):
 path = output / "tool.log"
 for attempt in range(1, 4):
  code = run_freshness_child(command, env, output)
  text = path.read_text(encoding="utf-8", errors="replace")
  refused = "The required source snapshot could not be taken (Consistent fresh source snapshot required); the command did not start."
  if code == 0 or attempt == 3 or refused not in text:
   return finish_result(text, code)
  path.replace(output / f"tool.attempt-{attempt}.log")


def main():
 parser = argparse.ArgumentParser(description=__doc__)
 parser.add_argument("component", choices=COMPONENTS, nargs="?")
 parser.add_argument("tag", nargs="?")
 parser.add_argument("--verify-existing", metavar="TAG")
 args = parser.parse_args()
 if args.verify_existing is not None:
  if args.component or args.tag or not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,60}", args.verify_existing): parser.error("Portable existing tag required")
  result = verify_existing(GENERATED / args.verify_existing)
  print(json.dumps(result))
  return 0 if result["valid"] else 1
 if args.component is None or args.tag is None: parser.error("Component and tag required")
 if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,60}", args.tag): parser.error("Portable tag required")
 output = GENERATED / args.tag
 output.mkdir(exist_ok=False)
 (output / "owner.pid").write_text(str(os.getpid()) + "\n")
 signal.signal(signal.SIGTERM, cancel)
 folder, package = COMPONENTS[args.component]
 manifest = ROOT / "🌎️hub/🧩️compositions" / folder / "🧩️component/📦️packages/🦀️rust/Cargo.toml"
 command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--locked", "--manifest-path", str(manifest), "-p", package, "--lib", "descriptor_is_fresh", "--", "--exact", "--nocapture"]
 env = os.environ | {"SEMIO_LANGUAGE":"en", "RUST_TEST_THREADS":"1", "SEMIO_SOURCE_SNAPSHOT_FRESH":"1"}
 status = {"exit":1, "namedTests":0, "sources":[], "valid":False}
 try:
  status = run_freshness_attempts(command, env, output)
  return 0 if status["valid"] else 1
 finally:
  temporary = output / "status.json.tmp"
  temporary.write_text(json.dumps(status) + "\n")
  temporary.replace(output / "status.json")

if __name__ == "__main__":
 try: sys.exit(main())
 except (Exception, KeyboardInterrupt) as error: print(f"Descriptor gate stopped: {error}", file=sys.stderr); sys.exit(1)
