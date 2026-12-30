from pathlib import Path
from base64 import b64encode
import subprocess,sys
from pypdf import PdfReader
import fitz
root=Path(__file__).parent
state=root/'🗑️generated'/'affordable-jpeg'
state.mkdir(parents=True,exist_ok=True)
fixture=state/'fixture.pdf'
reader=PdfReader(fixture,strict=True)
image=next(value.get_object() for value in reader.pages[0]['/Resources']['/XObject'].values() if value.get_object().get('/Subtype')=='/Image')
source=image._data
assert image['/Filter']=='/DCTDecode' and (image['/Width'],image['/Height'])==(257,193)
setup=(root/'jpeg-chain-check.py').read_text().split('with tempfile.TemporaryDirectory')[0]
env={'__file__':str(root/'jpeg-chain-check.py'),'__name__':'extract_only'}
exec(compile(setup,str(root/'jpeg-chain-check.py'),'exec'),env)
code=state/'chain.rs';code.write_text('\n'.join(env['units'][:-1]+((root/'jpeg-affordable-chain-driver.rs').read_text(),)))
exe=state/('chain.exe' if sys.platform=='win32' else 'chain')
rustc=['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-Awarnings',str(code)]
subprocess.run(rustc+['--target','wasm32-wasip2','--crate-type=lib','--emit=metadata','-o',str(state/'chain.rmeta')],check=True)
subprocess.run(rustc+['-O','-o',str(exe)],check=True)
(state/'source.txt').write_bytes(b'data:image/jpeg;base64,'+b64encode(source));(state/'source.jpg').write_bytes(source)
subprocess.run([str(exe),str(state/'source.txt'),str(state/'chain.rgba')],check=True)
subprocess.run([str(root/'🗑️generated'/'jpeg-extended'/'core'),str(state/'source.jpg'),str(state/'direct.rgba')],check=True)
actual=(state/'chain.rgba').read_bytes();assert actual==(state/'direct.rgba').read_bytes()
ref=fitz.Pixmap(source);rgb=bytes(v for i,v in enumerate(actual) if i%4!=3)
d=[abs(a-b) for a,b in zip(rgb,ref.samples,strict=True)]
print('exact direct-core/chain match;',len(d),'channels; MuPDF MAE',round(sum(d)/len(d),4),'max',max(d))
