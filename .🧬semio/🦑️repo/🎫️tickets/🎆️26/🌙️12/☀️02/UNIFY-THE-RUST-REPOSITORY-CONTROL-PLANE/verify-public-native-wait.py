"""⏳ Verify a real marked capacity waiter, localized denial and owned cancellation."""
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
subject=Path(sys.argv[1]).resolve(strict=True)
root=Path.cwd()
schema=next(root.glob("🧰*/🔨*/🏃*process/🏗*build/🌡*host-capacity/🧬*schema/🔣*.json"))
messages=json.loads(schema.read_bytes())["definitions"]["Messages"]["const"]
facts=[]
with tempfile.TemporaryDirectory(dir=generated,prefix="native-wait-") as temp:
    for lang in ("en","de"):
        scope=Path(temp)/lang
        scope.mkdir()
        gate=scope/"gate"
        subprocess.run([generated/"capacity-lock-actor","--init",gate],check=True)
        env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in {"SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB"}}
        env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/"scheduler"),SEMIO_REPO_PROFILE="1")
        trace=scope/"stderr"
        with trace.open("wb") as err:
            child=subprocess.Popen([subject,"--repo",root,"--lang="+lang,"capacity","run","--jobs=1","--memory=12000","--",str(subject),"--repo",root,"--lang="+lang,"version"],stdout=subprocess.PIPE,stderr=err,env=env)
            try:
                until=time.monotonic()+20
                match=None
                while time.monotonic()<until and child.poll() is None:
                    content=trace.read_text()
                    match=next((key for key,text in messages[lang]["reasons"].items() if "("+text+")." in content),None)
                    if match and list((gate/"queue").glob("*.json")):break
                    time.sleep(.05)
                assert match and child.poll() is None,(lang,child.poll(),trace.read_text()[-1500:])
                started=time.monotonic()
                child.send_signal(signal.SIGINT)
                stdout,_=child.communicate(timeout=6)
                elapsed=(time.monotonic()-started)*1000
            finally:
                if child.poll() is None:
                    child.kill()
                    child.wait()
        content=trace.read_text()
        assert child.returncode==130 and "capacity.native.admission" in content and "capacity.native.child" not in content and "door.runtime" not in content
        assert not list((gate/"queue").glob("*.json")) and not list((gate/"grants").glob("*.json"))
        facts.append(dict(lang=lang,reason=match,exit=child.returncode,ms=elapsed))
sha=hashlib.sha256(subject.read_bytes()).hexdigest()
(generated/"routes"/("native-wait-reason-"+sha[:12]+".json")).write_text(json.dumps(dict(subject=sha,cases=facts),indent=2))
print(facts)
