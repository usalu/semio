"""🧪 Check the browser preload byte receipt against Python's independent SHA-256 oracle."""
import base64
import hashlib
import json
from pathlib import Path
import runpy
import subprocess
import tempfile

TICKET = Path(__file__).resolve().parent
GATE = runpy.run_path(str(TICKET / "run-chromium-acceptance.py"))
CASES = json.loads((TICKET / "chromium-preload-cases.json").read_text())

def main():
 for case in CASES:
  captured = base64.b64decode(case["capture"])
  probe = base64.b64decode(case["probe"])
  digest = hashlib.sha256(captured).hexdigest()
  oracle = subprocess.check_output(["repo", "tools", "exec", "--light", "node", "--", "--input-type=module", "-e", 'import { sha256 } from "@noble/hashes/sha2.js"; console.log(Buffer.from(sha256(Buffer.from(process.argv[1], "base64"))).toString("hex"))', case["capture"]], text=True).strip()
  assert oracle == digest, case
  try:
   captured.decode("utf-8")
   expected = probe == captured
  except UnicodeDecodeError:
   expected = False
  result = subprocess.run(["repo", "tools", "exec", "--light", "node", "--", "--input-type=module", "-e", "import { preloadReceipt } from "+json.dumps((TICKET / "chromium-preload.mjs").as_uri())+"; console.log(JSON.stringify(preloadReceipt(process.argv[1], process.argv[2])))", case["probe"], digest], capture_output=True, text=True)
  assert (result.returncode == 0) == expected == case["valid"], (case, result.stderr)
  if expected:
   receipt = json.loads(result.stdout)
   assert receipt["sha256"] == digest
  with tempfile.TemporaryDirectory() as folder:
   path = Path(folder) / "actions-preload.js"
   path.write_bytes(captured)
   try:
    actual_digest = GATE["capture_preload"](path)[1]
    assert actual_digest == digest
   except UnicodeDecodeError:
    assert not expected and case["name"] == "invalid-utf8"
   path.write_bytes(probe)
   try:
    GATE["verify_preload"](path, captured)
    unchanged = True
   except ValueError:
    unchanged = False
   assert unchanged == (probe == captured), case
 row = {"before":["a","b","c","d"], "after":["b","c","a","d"], "events":[{"type":"drop","trusted":True}], "errors":[], "preloadSha256":"a"*64}
 assert GATE["valid_probe"](row, "a"*64)
 assert not GATE["valid_probe"](row, "b"*64)
 del row["preloadSha256"]
 assert not GATE["valid_probe"](row, "a"*64)
 print("chromium preload cases passed")

if __name__ == "__main__": main()
