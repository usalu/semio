"""🧷 Exercise shared public process credit and external attachments on a frozen CLI."""
import os,subprocess,sys,time,json,hashlib
from pathlib import Path
t=Path(__file__).resolve().parent;g=t/'🗑️generated';end=time.monotonic()+600
while time.monotonic()<end:
    matches=sorted((g/'cs').glob('nested-credit-*/repo'),key=lambda p:p.stat().st_mtime)
    if matches:
        actor=matches[-1];digest=hashlib.file_digest(actor.open('rb'),'sha256').hexdigest()
        if (g/'routes'/('nested-base-'+digest[:12]+'.json')).is_file():break
    time.sleep(1)
else:raise TimeoutError('nested public actor')
out=subprocess.run([sys.executable,t/'verify-native-attachments.py',actor,'--exclusive'],capture_output=True,text=True,timeout=180)
if out.returncode:raise RuntimeError(out.stderr[-2000:])
row=json.loads(out.stdout.strip().splitlines()[-1]);assert row['independentAndOwnAccepted'] and row['both']>row['one'] and row['grantRetired']
row['sha256']=digest;(g/'routes'/('disjoint-credit-'+digest[:12]+'.json')).write_text(json.dumps(row,indent=2));print(row)
