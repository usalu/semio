from pathlib import Path
import json,struct,subprocess,sys,tempfile,zipfile,zlib
import fitz
root=Path(__file__).parent
law=json.loads((root/'png-zip-queue-boundaries.json').read_text())
assert law['chunkBytes']==4096 and law['queuePagesBeforeTailRollover']==256 and law['rolloverCasePages']==257 and law['writeWindows']==[7,4096]
script=root/'stored-zip-png-pipeline-check.py'
setup=script.read_text().split('with tempfile.TemporaryDirectory')[0]
old=sys.argv;sys.argv=[str(script),'--paged'];env={'__file__':str(script),'__name__':'extract_only'}
try:exec(compile(setup,str(script),'exec'),env)
finally:sys.argv=old
base=env['unit'];harness=env['harness'];assert base.endswith(harness)
model=(root/'png-zip-queue-model.rs').read_text()
old='for n in [0,1,4095,4096,4097]'
assert model.count(old)==1
model=model.replace(old,'for n in ['+','.join(map(str,law['sourceLengths']))+']')
with tempfile.TemporaryDirectory(prefix='queue-model-',dir=root/'🗑️generated') as d:
 work=Path(d);source=work/'queue.rs';source.write_text(base[:-len(harness)]+'\n'+model)
 binary=work/('queue.exe' if sys.platform=='win32' else 'queue')
 rustc=['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-Awarnings',str(source)]
 subprocess.run(rustc+['-O','-o',str(binary)],check=True)
 subprocess.run(rustc+['--target','wasm32-wasip2','--crate-type=lib','--emit=metadata','-o',str(work/'queue.rmeta')],check=True)
 subprocess.run([binary,str(work)],check=True)
 for window in law['writeWindows']:
  with zipfile.ZipFile(work/f'queued-{window}.zip') as archive:
   assert archive.testzip() is None
   assert archive.namelist()==[e['name'] for e in law['entries']]
   for e in law['entries']:
    data=archive.read(e['name']);assert data.startswith(b'\x89PNG\r\n\x1a\n')
    p=8;compressed=bytearray();last=None
    while p<len(data):
     n=struct.unpack_from('>I',data,p)[0];tag=data[p+4:p+8];body=data[p+8:p+8+n]
     assert struct.unpack_from('>I',data,p+8+n)[0]==zlib.crc32(tag+body)
     if tag==b'IDAT': compressed.extend(body)
     p+=n+12;last=tag
    assert p==len(data) and last==b'IEND'
    assert len(zlib.decompress(compressed))==(e['width']*4+1)*e['height']
    pix=fitz.Pixmap(data);assert (pix.width,pix.height,pix.n)==(e['width'],e['height'],4)
    assert pix.samples==env['expected'](e['width'],e['height'])
print('Queue model: 0/1/4095/4096/4097, 257-page rollover, denied/tail retry, end-frame gating; Python zipfile/zlib and MuPDF validated both ZIPs')
