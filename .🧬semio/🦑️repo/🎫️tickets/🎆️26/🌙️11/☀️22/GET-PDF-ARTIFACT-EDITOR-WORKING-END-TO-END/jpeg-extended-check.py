from pathlib import Path
from io import BytesIO
from PIL import Image, __version__ as pillow_version
import fitz
import json
import subprocess
import sys

root = Path(__file__).parent
state = root / '🗑️generated' / 'jpeg-extended'
state.mkdir(parents=True, exist_ok=True)
source = Path('🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🦀️.rs').read_text()
source = '\n'.join(line.replace(',semio_framework_value::RetireOwned', '') for line in source.splitlines() if not line.startswith('//!') and line.strip() != '#[derive(semio_framework_value::RetireOwned)]')
(state / 'core.rs').write_text((root / 'jpeg-core-test-shim.rs').read_text() + '\n' + source + '\n' + (root / 'jpeg-extended-driver.rs').read_text())
exe = state / ('core.exe' if sys.platform == 'win32' else 'core')
subprocess.run(['rustup', 'run', 'nightly-2026-07-20', 'rustc', '--edition=2021', '-C', 'opt-level=1', '-A', 'warnings', '--crate-name', 'jpeg_extended', str(state / 'core.rs'), '-o', str(exe)], check=True)

def make(width, height, gray):
    rgb = bytes(channel for y in range(height) for x in range(width) for channel in ((x*13+y*7+(x*y)%47)%256, (x*3+y*17+(x*y)%29)%256, (x*19+y*5+(x*y)%71)%256))
    image = Image.frombytes('RGB', (width,height), rgb)
    return image.convert('L') if gray else image

def stats(a,b):
    d = [abs(x-y) for x,y in zip(a,b,strict=True)]
    return {'mean':round(sum(d)/len(d),4), 'max':max(d), 'over2':sum(v>2 for v in d), 'over16':sum(v>16 for v in d), 'channels':len(d)}

cases = []
for gray in (True,False):
    for progressive in (False,True):
        for sampling in ((0,) if gray else (0,2)):
            for size in ((17,19),(64,48)):
                cases.append((gray,progressive,sampling,size,False))
cases.extend([(False,False,2,(65,49),True),(False,True,2,(65,49),True),(False,True,0,(65,49),True),(False,True,2,(17,17),False)])
results=[]
for gray,progressive,sampling,(width,height),restart in cases:
    name = f'{"gray" if gray else "rgb"}-{sampling}-{"progressive" if progressive else "sequential"}-{width}x{height}' + ('-restart' if restart else '')
    options = dict(format='JPEG',quality=87,subsampling=sampling,progressive=progressive)
    if restart: options['restart_marker_blocks']=2
    stream=BytesIO();make(width,height,gray).save(stream,**options);data=stream.getvalue()
    jpg=state/(name+'.jpg');out=state/(name+'.rgba');jpg.write_bytes(data)
    run=subprocess.run([str(exe),str(jpg),str(out)],capture_output=True,text=True)
    result={'case':name,'jpegBytes':len(data),'restartMarkers':sum(data.count(bytes((255,i))) for i in range(208,216)),'status':run.returncode,'driver':(run.stdout+run.stderr).strip()}
    if run.returncode == 0:
        raw=out.read_bytes();assert len(raw)==width*height*4 and raw[3::4]==b'\xff'*(width*height)
        actual=bytes(raw[i] for i in range(len(raw)) if i%4!=3)
        pix=fitz.Pixmap(data)
        ref=pix.samples if pix.n==3 else bytes(v for v in pix.samples for _ in range(3))
        assert (pix.width,pix.height)==(width,height)
        pil=Image.open(BytesIO(data)).convert('RGB').tobytes()
        result['mupdf']=stats(actual,ref);result['pillow']=stats(actual,pil);result['referenceDifference']=stats(ref,pil)
    assert run.returncode == 0, result
    if gray or sampling == 0: assert result['mupdf']['max'] <= 2, result
    if restart: assert result['restartMarkers'] > 0, result
    results.append(result)
    print(json.dumps(result),flush=True)
print(json.dumps({'pillowVersion':pillow_version,'mupdfVersion':fitz.VersionBind,'cases':len(results)}))

subprocess.run([sys.executable, str(root / 'jpeg-progressive-witness.py')], check=True)
