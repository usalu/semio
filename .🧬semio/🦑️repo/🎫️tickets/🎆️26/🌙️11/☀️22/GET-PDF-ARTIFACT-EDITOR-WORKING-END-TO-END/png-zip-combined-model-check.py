from pathlib import Path
import json,struct,subprocess,sys,tempfile,zipfile,zlib
import fitz
root=Path(__file__).parent
law=json.loads((root/'png-zip-queue-boundaries.json').read_text())
script=root/'stored-zip-png-pipeline-check.py';setup=script.read_text().split('with tempfile.TemporaryDirectory')[0]
old=sys.argv;sys.argv=[str(script),'--paged'];env={'__file__':str(script),'__name__':'extract_only'}
try:exec(compile(setup,str(script),'exec'),env)
finally:sys.argv=old
base=env['unit'];harness=env['harness'];assert base.endswith(harness)
model=(root/'png-zip-combined-model.rs').read_text()
with tempfile.TemporaryDirectory(prefix='queue-combined-',dir=root/'🗑️generated') as d:
 work=Path(d);source=work/'combined.rs';source.write_text(base[:-len(harness)]+'\n'+model)
 binary=work/('combined.exe' if sys.platform=='win32' else 'combined')
 rustc=['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-Awarnings',str(source)]
 subprocess.run(rustc+['-O','-o',str(binary)],check=True)
 subprocess.run(rustc+['--target','wasm32-wasip2','--crate-type=lib','--emit=metadata','-o',str(work/'combined.rmeta')],check=True)
 subprocess.run([binary,str(work)],check=True)
 for window in law['writeWindows']:
  with zipfile.ZipFile(work/f'combined-{window}.zip') as archive:
   assert archive.testzip() is None and archive.namelist()==[e['name'] for e in law['entries']]
   for e in law['entries']:
    data=archive.read(e['name']);p=8;compressed=bytearray();last=None
    assert data.startswith(b'\x89PNG\r\n\x1a\n')
    while p<len(data):
     n=struct.unpack_from('>I',data,p)[0];tag=data[p+4:p+8];body=data[p+8:p+8+n]
     assert struct.unpack_from('>I',data,p+8+n)[0]==zlib.crc32(tag+body)
     if tag==b'IDAT':compressed.extend(body)
     p+=n+12;last=tag
    assert p==len(data) and last==b'IEND' and len(zlib.decompress(compressed))==(e['width']*4+1)*e['height']
    pix=fitz.Pixmap(data);assert (pix.width,pix.height,pix.n)==(e['width'],e['height'],4)
    assert pix.samples==env['expected'](e['width'],e['height'])
print('Private ZIP writer and one donor: both archives independently verified; no actual framework receipts were simulated')
