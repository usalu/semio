"""🌳 Build the qualified ledger into the public CLI and exercise two nested grants."""
import hashlib,os,shutil,subprocess,sys,time
from pathlib import Path
ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
log=generated/'nested-credit-lock-fixed.log'
deadline=time.monotonic()+900
while time.monotonic()<deadline:
    result=log.read_text(errors='replace')[-4000:] if log.exists() else ''
    if 'test result: FAILED' in result or 'could not compile' in result:raise RuntimeError(result[-1800:])
    if 'test result: ok.' in result:break
    time.sleep(2)
else:raise TimeoutError('physical ledger tests')
subprocess.run(['repo','--lang=en','capacity','run','--memory=1536','--jobs=1','--','repo','--lang=en','tools','exec','--light','python','--',str(ticket/'verify-native.py'),'nested-credit-public','build','--locked','-p','semio-framework-repo-cli','--bin','repo'],check=True)
built=generated/'entry/debug/repo'
digest=hashlib.file_digest(built.open('rb'),'sha256').hexdigest()
actor=generated/'cs'/('nested-credit-'+digest[:12])/'repo'
actor.parent.mkdir(exist_ok=True)
if not actor.exists():shutil.copy2(built,actor)
assert hashlib.file_digest(actor.open('rb'),'sha256').hexdigest()==digest
subprocess.run([sys.executable,ticket/'probe-nested-base-ownership.py',actor],check=True,
    env=dict(os.environ,SEMIO_VERIFY_SINGLE_CREDIT='1'))
