"""🧪 Exercise preserve-only AppleDouble inventory using ticket scratch."""
import copy
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import struct
import sys
import tempfile
import time

sys.dont_write_bytecode = True
here = Path(__file__).parent
spec = importlib.util.spec_from_file_location('journal_sidecar',here/'journal-sidecar.py')
module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
cases = json.loads((here/'journal-sidecar-cases.json').read_text())['cases']
scratch = Path(tempfile.mkdtemp(prefix='sidecar-',dir=here/'🗑️generated'))
segment = '000000000129.jsonl'; side = '._'+segment; checkpoint = 'f'*64
for case in cases:
    root = scratch/case['name']; root.mkdir(); peer = root/segment; peer.write_bytes(b'journal\n')
    raw = bytearray(struct.pack('>II16sH',0x00051607,0x00020000,b'\0'*16,2)+struct.pack('>III',2,50,4)+struct.pack('>III',9,54,4)+b'abcdefgh')
    mutation = case['mutation']
    if mutation == 'zero': raw = bytearray(struct.pack('>II16sH',0x00051607,0x00020000,b'\0'*16,0))
    elif mutation == 'mac-filler': raw[8:24] = b'Mac OS X'+b' '*8
    elif mutation == 'mac-corrupt': raw[8:24] = b'Mac OS X'+b' '*7+b'!'
    elif mutation == 'opaque': struct.pack_into('>I',raw,26,12345)
    elif mutation == 'magic': raw[3] ^= 1
    elif mutation == 'version': raw[7] ^= 1
    elif mutation == 'reserved': raw[8] = 1
    elif mutation == 'short': raw = raw[:20]
    elif mutation == 'oversized': raw.extend(b'x'*(65537-len(raw)))
    elif mutation == 'table-limit': struct.pack_into('>H',raw,24,65)
    elif mutation == 'table-short': struct.pack_into('>H',raw,24,3)
    elif mutation == 'inside': struct.pack_into('>I',raw,30,49)
    elif mutation == 'overflow': struct.pack_into('>I',raw,34,1000)
    elif mutation == 'overlap': struct.pack_into('>I',raw,42,52)
    elif mutation == 'duplicate-id': struct.pack_into('>I',raw,38,2)
    path = root/side; path.write_bytes(raw)
    manifest = {'version':1,'checkpointSha256':checkpoint,'origin':'g1-m03','disposition':'preserve','sidecars':[{'name':side,'segment':segment,'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest()}]}
    if mutation == 'none': (scratch/'manifest.json').write_text(json.dumps(manifest))
    elif mutation == 'missing': path.unlink()
    elif mutation == 'missing-peer': peer.unlink()
    elif mutation == 'symlink': path.unlink(); path.symlink_to(peer)
    elif mutation == 'symlink-peer': peer.unlink(); peer.symlink_to(path)
    elif mutation == 'extra': (root/'._000000000130.jsonl').write_bytes(raw)
    elif mutation == 'other': (root/'unexpected').write_bytes(b'x')
    elif mutation == 'disposition': manifest['disposition'] = 'discard'
    elif mutation == 'origin': manifest['origin'] = 'g1-m04'
    elif mutation == 'checkpoint': manifest['checkpointSha256'] = 'e'*64
    elif mutation == 'name': manifest['sidecars'][0]['name'] = '._000000000130.jsonl'
    elif mutation == 'digest': manifest['sidecars'][0]['sha256'] = '0'*64
    elif mutation == 'aggregate':
        manifest['sidecars'] = [{'name':f'._{i:012}.jsonl','segment':f'{i:012}.jsonl','bytes':65536,'sha256':'0'*64} for i in range(65)]
    original_read = os.read; fired = [False]
    def raced(fd,size):
        data = original_read(fd,size)
        if mutation == 'race' and not fired[0] and data == raw: fired[0] = True; path.write_bytes(raw+b'x')
        return data
    fd = os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        os.read = raced
        try: allowed = module.verify(fd,manifest,checkpoint,'g1-m03',time.monotonic()+5)
        except (ValueError,OSError,TimeoutError) as error:
            if mutation == 'aggregate' and str(error) != 'aggregate size': raise
            allowed = False
        if allowed != case['allowed']: raise AssertionError(case['name'])
        if mutation not in ('missing','symlink','race') and not path.exists(): raise AssertionError('removed sidecar')
    finally: os.read = original_read; os.close(fd)
print(json.dumps({'cases':len(cases),'scratch':str(scratch),'test':'synthetic-only','receipt':False}))
