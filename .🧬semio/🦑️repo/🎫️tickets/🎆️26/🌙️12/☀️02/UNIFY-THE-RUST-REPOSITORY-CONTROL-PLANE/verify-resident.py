"""📡 Exercise real resident sockets, scoped HMACs, streaming and interrupts."""
import base64
import hashlib
import hmac
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import time
import tempfile

ticket = Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p/'Cargo.toml').exists())
generated = ticket/'🗑️generated'
binary = Path(sys.argv[1]).resolve() if len(sys.argv)>1 else generated/'entry/debug/repo'
os.chdir(generated)
checkout = root
root = generated/'r'
root.mkdir(exist_ok=True)
(root/'package.json').write_text('{"workspaces":[]}')
(root/'📋️project.json').write_text('{}')
if not (root/'🧰️framework').exists():
    (root/'🧰️framework').symlink_to(checkout/'🧰️framework', target_is_directory=True)
root_id = hashlib.sha256(b'semio-repo-service-v1\0'+os.fsencode(root)).hexdigest()[:12]
endpoint = Path('xdg')/('semio-repo-'+str(os.getuid()))/root_id
endpoint.mkdir(parents=True,exist_ok=True)
endpoint.chmod(0o700)
endpoint.parent.chmod(0o700)
key = os.urandom(32)
(endpoint/'key').write_bytes(key)
(endpoint/'key').chmod(0o600)
sock = endpoint/'s'
sock.unlink(missing_ok=True)
decode = lambda value: base64.urlsafe_b64decode(value+'='*(-len(value)%4))
environment = dict(os.environ, XDG_RUNTIME_DIR='xdg', SEMIO_WORKSPACE_ROOT=str(root), SEMIO_LANGUAGE='en', SEMIO_AGENT_ID='rust-client')
for name in ['SEMIO_SERVICE_TOKEN','SEMIO_RUN_DIRECTORY','SEMIO_MACHINE_STATE_DIRECTORY','SEMIO_TICKET_FOLDER']:
    environment.pop(name,None)
registry = tempfile.TemporaryDirectory(dir=generated, prefix="rs-")
environment["SEMIO_AGENT_SESSION_DIRECTORY"] = registry.name
environment.pop("SEMIO_AGENT_SESSION", None)
opened = subprocess.run([binary, "session", "open", "--agent=rust-client", "--json"], env=environment, capture_output=True, check=True, timeout=6)
session = json.loads(opened.stdout)
environment["SEMIO_AGENT_SESSION"] = session["address"]
agent = session["session"]["agent"]["id"]
with socket.socket(socket.AF_UNIX) as server:
    server.bind(str(sock))
    server.listen(1)
    server.settimeout(8)
    for scenario in ('binary', 'cancel', 'disconnect'):
        runs = root/'.cache/f/runs'
        before = set(runs.glob('*/run.json'))
        child = subprocess.Popen([binary,'run','isolated:test','--service=require'],env=environment,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
        try:
            stream, _ = server.accept()
            with stream, stream.makefile('rb') as reader:
                stream.settimeout(4)
                hello = json.loads(reader.readline())
                request = json.loads(reader.readline())
                assert hello['client']['pid'] == child.pid and hello['client']['lane'] == agent
                assert request['args']==['isolated:test'] and request['command']=='run'
                version,body,mac=hello['cap'].split('.')
                token=json.loads(decode(body))
                digest=hmac.digest(key,token['id'].encode(),'sha256')
                for caveat in token['caveats']:
                    digest=hmac.digest(digest,json.dumps(caveat,sort_keys=True,separators=(',',':')).encode(),'sha256')
                assert version=='v1' and hmac.compare_digest(digest,decode(mac))
                assert token['caveats'][2]['v']==root_id and token['caveats'][3]['v']==agent
                assert token['caveats'][1]['v']>1000*time.time()
                stream.sendall(b'{"t":"accepted","id":1}\n')
                if scenario=='binary':
                    stream.sendall(b'{"t":"output","id":1,"stream":"stdout","b64":"AP8="}\n{"t":"result","id":1,"exit":23}\n')
                if scenario=='cancel':
                    child.send_signal(signal.SIGINT)
                    assert json.loads(reader.readline())=={'t':'cancel','id':1}
                    stream.sendall(b'{"t":"result","id":1,"exit":130}\n')
            out,err=child.communicate(timeout=6)
            assert child.returncode=={'binary':23,'cancel':130,'disconnect':70}[scenario], (child.returncode,err)
            if scenario=='binary': assert out==b'\0\xff'
            if scenario=='disconnect': assert b'ended the connection' in err
            created = set(runs.glob('*/run.json')) - before
            assert len(created)==1, created
            path = created.pop()
            record = json.loads(path.read_text())
            assert record['state']=='finished' and record['exitCode']==child.returncode
            assert (path.parent/'output.log').read_bytes()==out
            print(scenario,'passed with finalized receipt')
        finally:
            if child.poll() is None: child.kill();child.wait()
sock.unlink()
