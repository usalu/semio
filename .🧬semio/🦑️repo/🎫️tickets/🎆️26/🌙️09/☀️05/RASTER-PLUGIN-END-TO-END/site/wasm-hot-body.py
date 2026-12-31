#!/usr/bin/env python3
"""🔬 Locate one sampled function within an exact staged Wasm core."""
from pathlib import Path
import argparse, hashlib, json, re, zlib, tempfile
from bisect import bisect_right
from io import BytesIO
from struct import unpack
parser=argparse.ArgumentParser()
parser.add_argument('site',type=Path)
parser.add_argument('--stack',type=Path,help='read function indices and program counters from a browser trap log')
parser.add_argument('--small-bodies',action='store_true',help='show complete function bodies of up to 512 bytes')
parser.add_argument('--locations',action='store_true',help='resolve retained Rust source-location constants in sampled functions')
arguments=parser.parse_args()
site=arguments.site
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
def matching_locations(bodies, segments):
 starts=sorted(segments)
 def at(offset,size):
  index=bisect_right(starts, offset)-1
  if index<0: return b''
  start=starts[index]
  return segments[start][offset-start:offset-start+size]
 for index,code in bodies.items():
  locations=set()
  for immediate in re.finditer(rb'A[\x80-\xff]{3}[\x01-\x3f]',code):
   pointer=leb(BytesIO(immediate.group()[1:]))
   location=at(pointer,16)
   if len(location)!=16: continue
   source,length,line,column=unpack('<IIII',location)
   if not (4<=length<=512 and 1<=line<=60000 and 1<=column<=6000): continue
   name=at(source,length)
   if len(name)!=length or not name.endswith(b'.rs'): continue
   try: path=name.decode('utf-8')
   except UnicodeDecodeError: continue
   if '/' in path and path.isprintable(): locations.add((immediate.start(),path,line,column))
  for offset,path,line,column in sorted(locations):
   print(f'index={index} relative={offset} static_location={path}:{line}:{column}')

with tempfile.NamedTemporaryFile(dir=root) as core:
 digest=hashlib.sha256();dec=zlib.decompressobj(31)
 for part in entry['parts']:
  with (site/part['path'].lstrip('/')).open('rb') as src:
   while chunk:=src.read(65536): digest.update(chunk);core.write(dec.decompress(chunk))
 core.write(dec.flush());core.flush()
 if digest.hexdigest()!=entry['sha256'] or not dec.eof:raise ValueError('compressed identity')
 core.seek(0)
 if core.read(8)!=b'\0asm\x01\0\0\0':raise ValueError('not a core module')
 imports=0
 bodies={}
 targets={59077:{38062353},58913:{38030545},58941:{38038956},40901:{30606002},211419:{93270925},103775:{54329576}}
 if arguments.stack:
  targets={}
  for index,offset in re.findall(r'wasm-function\[(\d+)\]:(0x[0-9a-f]+)',arguments.stack.read_text(encoding='utf-8')):
   targets.setdefault(int(index),set()).add(int(offset,16))
  if not targets: parser.error('the browser log contains no Wasm frames')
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
    if arguments.locations and index in targets:
     bodies[index]=core.read(length)
    for sampled in sorted(targets.get(index, ())):
     print(f"index={index} body_offset={body} body_bytes={length} sampled={sampled} relative={sampled-body} inside={body<=sampled<body+length}")
     if arguments.small_bodies and length<=512:
      core.seek(body);print("body_hex="+core.read(length).hex())
     else:
      core.seek(max(body,sampled-32));print("around_hex="+core.read(min(80,body+length-max(body,sampled-32))).hex())
    core.seek(body+length)
    if index>=max(targets):break

   if not arguments.locations: break
  elif kind==11 and arguments.locations:
   segments={}
   for _ in range(leb(core)):
    mode=leb(core)
    if mode==1:
     core.seek(leb(core),1)
     continue
    if mode==2: leb(core)
    if mode not in (0,2) or core.read(1)!=b'\x41': raise ValueError('unsupported Wasm data base')
    offset=leb(core)
    if core.read(1)!=b'\x0b': raise ValueError('unclosed Wasm data offset')
    segments[offset]=core.read(leb(core))
   matching_locations(bodies,segments)
   break
  core.seek(end)
