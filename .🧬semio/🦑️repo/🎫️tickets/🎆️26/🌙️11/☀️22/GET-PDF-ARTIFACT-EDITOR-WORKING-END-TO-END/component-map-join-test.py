import gzip, hashlib, json, pathlib, subprocess, sys
p = pathlib.Path(__file__).parent
out = p / '🗑️generated' / 'map-join-test'
out.mkdir(parents=True, exist_ok=True)
script = p / 'component-map-join.py'
def sha(data): return hashlib.sha256(data).hexdigest()
def run(component, served, mapping, binding, index, ok):
    r = subprocess.run([sys.executable, str(script), str(component), str(served), str(mapping), str(binding), str(index)], capture_output=True, text=True)
    assert (r.returncode == 0) == ok, (r.returncode, r.stdout, r.stderr)
    return json.loads(r.stdout) if ok else r.stderr

def datafile(name, data):
    path = out / name; path.write_bytes(data); return path

core = b'\0asm\1\0\0\0' + b'\x02\x07\x01\x01m\x01f\x00\x00' + b'\x03\x02\x01\x00' + b'\x0a\x04\x01\x02\x00\x0b'
component_bytes = b'\0asm\x0d\0\x01\0' + b'\x01' + bytes([len(core)]) + core
mapping_bytes = b' - 100 4 CODE\n - 101 3 a.o:(first)\n - 101 3 first\n - 101 3 alias\n'
component = datafile('synthetic.wasm',component_bytes)
served = datafile('synthetic.gz',gzip.compress(core,mtime=0))
mapping = datafile('synthetic.map',mapping_bytes)
binding = datafile('synthetic.json',json.dumps({'componentSha256':sha(component_bytes),'mapSha256':sha(mapping_bytes),'coreOrdinal':0}).encode())
r = run(component,served,mapping,binding,1,True)
assert r['importedFunctions'] == 1
assert r['functions'] == [{'index':1,'definedIndex':0,'codePrefix':1,'codeContent':2,'codeEnd':4,'mapOffset':257,'aliases':['alias','first']}]
assert 'imported' in run(component,served,mapping,binding,0,False)
assert 'not a member' in run(component,served,mapping,binding,2,False)
wrong = datafile('wrong.map',mapping_bytes.replace(b'first',b'other'))
assert 'binding digest mismatch' in run(component,served,wrong,binding,1,False)
corrupt = datafile('wrong.gz',gzip.compress(core[:-1]+b'\x00',mtime=0))
assert 'section mismatch' in run(component,corrupt,mapping,binding,1,False)

fixture = json.loads((p/'pdf-map-join-fixture.json').read_text())
raw = (p/'🗑️generated/pdf-map-probe.wasm').read_bytes()
assert sha(raw) == fixture['componentSha256']
# Pinned probe has one-byte component-section length prefix of two bytes; the established core starts at byte 11.
probe_core = raw[11:]
# Parse the core's section stream only to locate its end, independently from the joiner.
pos=8
while pos < len(probe_core):
    pos += 1; size=0; shift=0
    while True:
        c=probe_core[pos];pos+=1;size|=(c&127)<<shift;shift+=7
        if c<128:break
    if pos+size>len(probe_core):break
    pos+=size
    if pos==len(probe_core):break
# The probe component may contain later component sections: use the parent section's ULEB length.
i=9; length=0; shift=0
while True:
    c=raw[i];i+=1;length|=(c&127)<<shift;shift+=7
    if c<128:break
assert i==11
probe_core=raw[i:i+length]
probe_served=datafile('probe.gz',gzip.compress(probe_core,mtime=0))
probe_map=p/'🗑️generated/pdf-map-probe.map'
assert sha(probe_map.read_bytes())==fixture['mapSha256']
probe_binding=datafile('probe.json',json.dumps({'componentSha256':fixture['componentSha256'],'mapSha256':fixture['mapSha256'],'coreOrdinal':0}).encode())
r=run(p/'🗑️generated/pdf-map-probe.wasm',probe_served,probe_map,probe_binding,fixture['functionIndex'],True)
f=r['functions'][0]
assert f['aliases']==['semio_pdf_sample'] and f['mapOffset']==fixture['mapOffset'] and f['codeEnd']-f['codePrefix']==fixture['mapSize']
print('synthetic imported index, exact extent, aliases, refusals and pinned probe passed')
