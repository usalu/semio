import hashlib, json, pathlib, subprocess, sys, time
root = pathlib.Path(__file__).resolve().parent
folder = root / '🗑️generated' / 'capture-bind-test'
folder.mkdir(parents=True,exist_ok=True)
def sha(b): return hashlib.sha256(b).hexdigest()
def write(path, obj): path.write_text(json.dumps(obj))
raw = folder/'component.wasm'; raw.write_bytes(b'probe')
mapfile = folder/'unique.map'; mapfile.write_bytes(b' - 1 1 CODE\n')
output = folder/('binding-' + str(time.time_ns()) + '.json')
receiptpath = folder/'receipt.json'; capturepath = folder/'capture.json'
flag = 'link-arg=--Map=' + str(mapfile)
command = ['build','--config',flag]
name = 'semio_hub_stdio_pdf_1_7_editor_prototype_component'
package = 'semio-hub-stdio-pdf-1-7-editor-prototype-component'
receipt = {'schema':'semio.cargo.provenance-receipt/v1','status':0,'cancelled':False,'args':command,'strings':[str(raw)],'units':[{'observedAtMs':mapfile.stat().st_mtime_ns//1000000,'message':{'reason':'compiler-artifact','target':{'name':name},'fresh':False,'filenames':[str(raw)]},'artifacts':[{'path':0,'sha256':sha(b'probe')}]}]}
write(receiptpath,receipt)
capture={'schema':'semio.cargo.capture/v1','exit':{'status':0},'command':command,'receipt':{'path':str(receiptpath),'sha256':sha(receiptpath.read_bytes())},'graph':{'units':[{'packageName':package,'name':name,'compilerFlags':['-C',flag]}]}}
write(capturepath,capture)
def run(ok):
    p=subprocess.run([sys.executable,str(root/'capture-map-bind.py'),str(capturepath),str(mapfile),str(output)],capture_output=True,text=True)
    assert (p.returncode==0)==ok,(p.stdout,p.stderr)
    return p
p=run(True); bound=json.loads(output.read_text()); assert bound['componentSha256']==sha(b'probe') and bound['mapSha256']==sha(mapfile.read_bytes())
output.unlink()
receiptpath.write_text('{}'); assert 'receipt digest mismatch' in run(False).stderr
write(receiptpath,receipt)
raw.write_bytes(b'tampered'); assert 'raw component digest' in run(False).stderr
raw.write_bytes(b'probe')
capture['graph']['units'][0]['compilerFlags']=[];write(capturepath,capture);assert 'did not receive map flag' in run(False).stderr
capture['graph']['units'][0]['compilerFlags']=['-C',flag];capture['command']=['build'];write(capturepath,capture);assert 'commands differ' in run(False).stderr
assert not output.exists()
print('capture binding and refusal cases passed')
