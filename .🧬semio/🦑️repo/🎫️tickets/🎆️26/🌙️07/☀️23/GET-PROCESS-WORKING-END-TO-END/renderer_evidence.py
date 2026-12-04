#!/usr/bin/env python3
"""🔎 Verify pinned renderer inputs and browser module evidence."""
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import sys
from urllib.parse import unquote, urlsplit

WORLD = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost"
MODULES = frozenset((f"{WORLD}/🟦️.tsx", f"{WORLD}/🧱️instance-layers/🟦️.tsx", f"{WORLD}/🧭️fit-and-presence/🔸️meshes-ref/🟦️.ts"))
DIGEST = re.compile(r"[0-9a-f]{64}\Z")
WORKSPACE = Path(__file__).resolve().parents[7]

def sha(data): return hashlib.sha256(data).hexdigest()

def verify_inputs(manifest, expected=None, root=WORKSPACE):
 data = manifest.read_bytes()
 digest = sha(data)
 if expected is not None and digest != expected: raise ValueError("renderer manifest changed")
 def unique(pairs):
  result = {}
  for key, value in pairs:
   if key in result: raise ValueError("duplicate renderer input")
   result[key] = value
  return result
 inputs = json.loads(data, object_pairs_hook=unique)
 if not isinstance(inputs, dict) or not MODULES <= inputs.keys(): raise ValueError("renderer manifest missing modules")
 for name, value in inputs.items():
  path = PurePosixPath(name)
  if not name or path.is_absolute() or path.as_posix() != name or any(part in (".", "..") for part in path.parts) or not isinstance(value, str) or not DIGEST.fullmatch(value): raise ValueError("invalid renderer input")
  source = (root / name).resolve()
  if root.resolve() not in source.parents or sha(source.read_bytes()) != value: raise ValueError(f"renderer source changed: {name}")
 return digest

def verify_proof(proof, digest, origin="http://127.0.0.1:6022/"):
 try:
  if not isinstance(proof, dict) or proof.get("manifestSha256") != digest: return False
  modules = proof["modules"]
  if not isinstance(modules, dict) or set(modules) != MODULES: return False
  expected = urlsplit(origin)
  if expected.scheme != "http" or not expected.hostname or expected.username or expected.password: return False
  for source, entry in modules.items():
   if not isinstance(entry, dict) or not isinstance(entry.get("sha256"), str) or not DIGEST.fullmatch(entry["sha256"]) or not isinstance(entry.get("url"), str): return False
   url = urlsplit(entry["url"])
   if url.scheme != "http" or url.username or url.password or url.fragment or (url.hostname, url.port or 80) != (expected.hostname, expected.port or 80): return False
   path = unquote(url.path, errors="strict")
   absolute = (WORKSPACE / source).as_posix().lstrip("/")
   if path != f"/{source}" and (not path.startswith("/@fs/") or path.removeprefix("/@fs/").lstrip("/") != absolute): return False
  return True
 except (ValueError, KeyError, TypeError): return False

if __name__ == "__main__":
 try: print(verify_inputs(Path(sys.argv[1]), sys.argv[2] if len(sys.argv) > 2 else None))
 except (OSError, ValueError, TypeError) as error:
  print(error, file=sys.stderr); sys.exit(1)
