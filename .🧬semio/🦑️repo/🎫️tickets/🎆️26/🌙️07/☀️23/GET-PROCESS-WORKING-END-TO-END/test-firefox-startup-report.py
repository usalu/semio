"""🧪 Exercise actual Firefox startup failure reports without launching a browser."""
import json
import os
from pathlib import Path
import socket
import shutil
import subprocess
import tempfile
import time

T=Path(__file__).resolve().parent
G=T/'🗑️generated'
with tempfile.TemporaryDirectory(dir=G) as folder, socket.socket() as listener:
 listener.bind(('127.0.0.1',0));listener.listen()
 tag='startup-report-test-'+str(os.getpid());report=G/f'{tag}-report.json'
 env=dict(os.environ,TAG=tag,STEPS='[{"name":"one","js":"1"}]',BIDI_PORT=str(listener.getsockname()[1]),HUB_RECEIPT='',ROBOTIC_RECEIPT='',FIREFOX_BINARY=str(Path(folder)/'must-not-run'),BROWSER_RETRY_PREVIEW='0')
 try:
  result=subprocess.run(['repo','tools','exec','--light','bun','--',str(T/'verify-process-firefox-bidi.ts')],env=env,capture_output=True,text=True,timeout=20)
  assert result.returncode != 0, result.stderr
  data=json.loads(report.read_text()); run=data['run']
  assert run['startupPhase']=='port' and run['passed'] is False and run['ranSteps']==0 and run['expectedSteps']==1
  assert data['stepResults']==[] and data['consoleErrors']==[] and run['savedFiles']=={}
  assert run['failures'] and not list(Path(folder).glob('must-not-run'))
  print('Firefox occupied-port failure report passed')
 finally: report.unlink(missing_ok=True)

with tempfile.TemporaryDirectory(dir=G) as folder:
 root=Path(folder)
 bun=subprocess.run(['repo','tools','exec','--light','bun','--','-p','process.execPath'],capture_output=True,text=True,check=True).stdout.strip()
 fake=root/('fake-firefox.exe' if os.name=='nt' else 'fake-firefox')
 if os.name=='nt':
  subprocess.run(['repo','tools','exec','--light','bun','--','build','--compile',str(T/'fake-firefox-startup.ts'),'--outfile',str(fake)],check=True,capture_output=True,text=True,timeout=120)
 else:
  fake.write_text('#!'+bun+'\n'+(T/'fake-firefox-startup.ts').read_text());fake.chmod(0o755)
 for phase in ('session-new','session-subscribe','context-tree','viewport','user-preload','hmr-preload','navigate','empty-tree','bad-json','crash','missing-binary'):
  with socket.socket() as reserve:
   reserve.bind(('127.0.0.1',0));port=reserve.getsockname()[1]
  tag='startup-'+phase+'-'+str(os.getpid());report=G/f'{tag}-report.json'; calls=root/f'{phase}.log'; identity=root/f'{phase}.identity'
  env=dict(os.environ,TAG=tag,STEPS='[{"name":"one","js":"1"}]',BIDI_PORT=str(port),HUB_RECEIPT='',ROBOTIC_RECEIPT='',FIREFOX_BINARY=str(root/'absent' if phase=='missing-binary' else fake),BROWSER_RETRY_PREVIEW='0',PRELOAD='() => {}',FAKE_BIDI_ERROR=phase,FAKE_BIDI_LOG=str(calls),FAKE_IDENTITY=str(identity))
  try:
   result=subprocess.run(['repo','tools','exec','--light','bun','--',str(T/'verify-process-firefox-bidi.ts')],env=env,capture_output=True,text=True,timeout=20)
   assert result.returncode != 0, (phase,result.stderr)
   data=json.loads(report.read_text()); run=data['run']
   assert run['startupPhase'] in (('firefox-launch','connect') if phase=='missing-binary' else ('session-new',) if phase in ('crash','bad-json') else ('context-tree',) if phase=='empty-tree' else (phase,)), (phase,run,result.stderr)
   assert run['passed'] is False and run['ranSteps']==0 and run['expectedSteps']==1 and data['stepResults']==[]
   if phase!='missing-binary':
    seen=calls.read_text().splitlines();assert seen[-1]==('session-new' if phase in ('crash','bad-json') else 'context-tree' if phase=='empty-tree' else phase) and 'script.evaluate' not in seen,(phase,seen)
    observed=json.loads(identity.read_text()); assert not Path(observed['profile']).exists(), phase
    if phase=='crash':
     copies=[marker for marker in G.glob('crash-data-*/pending/marker') if marker.read_text()==str(identity)]
     assert len(copies)==1, copies
     shutil.rmtree(copies[0].parent.parent)
    deadline=time.monotonic()+3
    while True:
     with socket.socket() as probe:
      probe.settimeout(0.2)
      if probe.connect_ex(('127.0.0.1',port)) != 0: break
     if time.monotonic()>deadline: raise AssertionError(f"fake Firefox listener still alive: {phase}")
     time.sleep(0.05)
  finally: report.unlink(missing_ok=True)
 print('Fake Firefox protocol failures and launch cleanup passed')

with tempfile.TemporaryDirectory(dir=G) as folder:
 tag='startup-receipt-'+str(os.getpid());report=G/f'{tag}-report.json'
 env=dict(os.environ,TAG=tag,STEPS='[{"name":"one","js":"1"}]',HUB_RECEIPT=str(Path(folder)/'absent-receipt'),ROBOTIC_RECEIPT='',FIREFOX_BINARY=str(Path(folder)/'must-not-run'),BROWSER_RETRY_PREVIEW='0')
 try:
  result=subprocess.run(['repo','tools','exec','--light','bun','--',str(T/'verify-process-firefox-bidi.ts')],env=env,capture_output=True,text=True,timeout=20)
  assert result.returncode != 0
  data=json.loads(report.read_text());assert data['run']['startupPhase']=='receipt-preflight' and data['run']['ranSteps']==0
  assert data['run']['failures'] and data['stepResults']==[]
 finally: report.unlink(missing_ok=True)
 print('Firefox receipt preflight failure report passed')
