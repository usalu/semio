"""🧪 Verify real receipt fetch timeouts produce a failed pre-browser report."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import subprocess
import tempfile
from threading import Thread
import time

T=Path(__file__).resolve().parent
G=T/'🗑️generated'
class Preview(BaseHTTPRequestHandler):
 def do_GET(self): time.sleep(35)
 def log_message(self,*args): pass
with tempfile.TemporaryDirectory(dir=G) as folder, ThreadingHTTPServer(('127.0.0.1',0),Preview) as server:
 thread=Thread(target=server.serve_forever,daemon=True);thread.start()
 tag='preflight-timeout-test-'+str(os.getpid()); receipt=Path(folder)/'receipt.json';receipt.write_text('{"wasmSha256":"test"}')
 report=G/f'{tag}-report.json'
 env=dict(os.environ,TAG=tag,STEPS='[{"name":"one","js":"1"}]',HUB_RECEIPT=str(receipt),ROBOTIC_RECEIPT='',PROCESS_URL=f'http://127.0.0.1:{server.server_port}/',FIREFOX_BINARY=str(Path(folder)/'firefox-must-not-run'),BROWSER_RETRY_PREVIEW='0')
 try:
  result=subprocess.run(['repo','tools','exec','--light','bun','--',str(T/'verify-process-firefox-bidi.ts')],env=env,capture_output=True,text=True,timeout=40)
  assert result.returncode != 0, result.stderr
  data=json.loads(report.read_text()); run=data['run']; failure=run['receiptFailure']
  assert failure['phase']=='preflight' and failure['name']=='TimeoutError' and failure['failedAt']-failure['attemptStartedAt'] >= 9000
  assert run['ranSteps']==0 and run['expectedSteps']==1 and run['savedFiles']=={} and not run['passed']
  assert data['errors']==data['consoleErrors']==data['all']==data['stepResults']==[]
  assert run['failures']==['TimeoutError: The operation timed out.']
  assert not list(Path(folder).glob('firefox*'))
  print('Real preflight timeout recorded before Firefox launch')
 finally:
  report.unlink(missing_ok=True);server.shutdown();thread.join()
