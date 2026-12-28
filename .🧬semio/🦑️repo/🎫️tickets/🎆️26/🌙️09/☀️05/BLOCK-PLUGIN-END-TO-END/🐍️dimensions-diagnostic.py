from functools import partial
from hashlib import sha256
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
from uuid import uuid4
import json, os, subprocess

root = Path(__file__).parent
site = (root / "🗑️generated/site").resolve(strict=True)
receipt = site / ".semio-site.json"
digest = sha256(receipt.read_bytes()).hexdigest()
output = root / "🗑️generated/browser-failures" / ("dimensions-" + uuid4().hex)
output.mkdir(parents=True)
class Handler(SimpleHTTPRequestHandler):
 def log_message(self, format, *args): pass
with ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, directory=str(site))) as server:
 thread = Thread(target=server.serve_forever, daemon=True); thread.start()
 try:
  origin = f"http://127.0.0.1:{server.server_port}/"
  print(json.dumps({"candidate":str(site), "receiptSha256":digest, "origin":origin, "output":str(output)}), flush=True)
  subprocess.run(["repo","tools","exec","--light","bun","--",str(root / "🧪️pages-dimensions-diagnostic.ts"),origin,"chrome"],check=True,env={**os.environ,"SEMIO_BROWSER_DIAGNOSTICS":str(output)})
 finally:
  server.shutdown();thread.join()
if sha256(receipt.read_bytes()).hexdigest() != digest: raise RuntimeError("candidate receipt changed during diagnosis")
print("receipt unchanged",flush=True)
