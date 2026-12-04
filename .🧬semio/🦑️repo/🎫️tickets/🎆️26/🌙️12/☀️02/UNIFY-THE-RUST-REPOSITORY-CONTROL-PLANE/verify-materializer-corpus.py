"""🔏️ Compare a real finite worker and the independent JSON/Base64 source encoding."""
from pathlib import Path
import base64,hashlib,json,sys,tempfile,subprocess
ticket=Path(__file__).resolve().parent
g=ticket/'🗑️generated'
inventory=json.loads(Path(sys.argv[2]).read_bytes())
root=Path(inventory['root'])
assert root.exists()
def canonical(value):
    return json.dumps(value,ensure_ascii=False,separators=(',',':')).encode()
encoded=hashlib.sha256()
count=0
def emit(chunk):
    global count
    encoded.update(chunk);count+=len(chunk)
emit(canonical(dict(version=1,root=str(root),entry=inventory['entry']))[:-1]+b',"files":[')
for index,row in enumerate(inventory['files']):
    body=(root/row['path']).read_bytes()
    assert hashlib.sha256(body).hexdigest()==row['sha256']
    payload=dict(path=row['path'],sha256=row['sha256'],base64=base64.b64encode(body).decode(),imports=row['imports'])
    emit((b',' if index else b'')+canonical(payload))
emit(b']}')
if len(sys.argv)>3:
    output=Path(sys.argv[3])
    receipt=json.loads(sys.argv[4])
    assert receipt['sha256']==encoded.hexdigest() and receipt['bytes']==count
    assert output.stat().st_size==count and hashlib.sha256(output.read_bytes()).hexdigest()==encoded.hexdigest()
    print(json.dumps(dict(files=len(inventory['files']),bytes=count,sha256=encoded.hexdigest())))
    sys.exit(0)
with tempfile.TemporaryDirectory(dir=g) as directory:
    output=Path(directory)/'body'
    inventory['output']=str(output)
    p=subprocess.run([sys.argv[1],'--materialize-source-closure-v1'],input=canonical(inventory),capture_output=True,timeout=60,check=True)
    receipt=json.loads(p.stdout)
    assert receipt==dict(version=1,bytes=count,sha256=encoded.hexdigest())
    assert output.stat().st_size==count and hashlib.sha256(output.read_bytes()).hexdigest()==encoded.hexdigest()
    print(json.dumps(dict(files=len(inventory['files']),**receipt)))
