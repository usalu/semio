#!/usr/bin/env python3
"""🔬 Locate one sampled function within an exact staged Wasm core."""
from pathlib import Path
import argparse, hashlib, json, zlib, tempfile
parser=argparse.ArgumentParser();parser.add_argument('site',type=Path);site=parser.parse_args().site
entry=json.loads((site/'semio-site.json').read_text())['files'][0]
root=Path(__file__).parent.parent/'🗑️generated'; root.mkdir(exist_ok=True)
def leb(f):
 value=0;shift=0
 while True:
  byte=f.read(1)
  if not byte: raise EOFError('truncated LEB')
  b=byte[0];value|=(b&127)<<shift
  if b<128:return value
  shift+=7
  if shift>70:raise ValueError('overlong LEB')
def string(f):
 size=leb(f);f.seek(size,1)
def limits(f):
 flags=leb(f);leb(f)
 if flags&1:leb(f)
 if flags&8:leb(f)
with tempfile.NamedTemporaryFile(dir=root) as core:
 digest=hashlib.sha256();dec=zlib.decompressobj(31)
 for part in entry['parts']:
  with (site/part['path'].lstrip('/')).open('rb') as src:
   while chunk:=src.read(65536): digest.update(chunk);core.write(dec.decompress(chunk))
 core.write(dec.flush());core.flush()
 if digest.hexdigest()!=entry['sha256'] or not dec.eof:raise ValueError('compressed identity')
 core.seek(0)
 if core.read(8)!=b'\0asm\x01\0\0\0':raise ValueError('not a core module')
 imports=0; targets={59077:38062353,58913:38030545,58941:38038956,40901:30606002,211419:93270925,103775:54329576}
 while section:=core.read(1):
  size=leb(core);start=core.tell();end=start+size;kind=section[0]
  if kind==2:
   for _ in range(leb(core)):
    string(core);string(core);k=core.read(1)[0]
    if k==0:leb(core);imports+=1
    elif k==1:core.read(1);limits(core)
    elif k==2:limits(core)
    elif k==3:core.read(2)
    elif k==4:leb(core);leb(core)
    else:raise ValueError(f'import kind {k}')
  elif kind==10:
   count=leb(core)
   for i in range(count):
    length=leb(core);body=core.tell();index=i+imports
    if index in targets:
     sampled=targets[index];print(f"index={index} body_offset={body} body_bytes={length} sampled={sampled} relative={sampled-body} inside={body<=sampled<body+length}")
     core.seek(max(body,sampled-32));print("around_hex="+core.read(min(80,body+length-max(body,sampled-32))).hex())
    core.seek(body+length)
    if index>=max(targets):break

   break
  core.seek(end)
