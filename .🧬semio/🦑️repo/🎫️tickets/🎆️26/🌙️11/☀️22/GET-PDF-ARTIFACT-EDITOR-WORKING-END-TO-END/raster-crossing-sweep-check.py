from pathlib import Path
import subprocess,tempfile,re,sys,json
root=Path(__file__).parent
for p in (root/'🗑️generated'/'oracle-venv').glob('lib/python*/site-packages'):sys.path.insert(0,str(p))
import fitz
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖼️page-picture/🦀️.rs");s=p.read_text()
types=s[s.index('struct Mask {'):s.index('impl Picture {')];rect=re.search(r'^impl RectCoverage \{[\s\S]+?^\}',s,re.M)[0];subrows=re.search(r'^const SUBROWS: usize = \d+;',s,re.M)[0]
old=(root/'🗑️generated/raster-crossing-original.rs').read_text();live=re.search(r'^    fn coverage\([\s\S]+?^    \}',s,re.M)[0];staged=(root/'🗑️generated/raster-crossing-sweep.rs').read_text();candidate=live.replace('fn coverage(', 'fn coverage_sweep(',1) if '--mounted' in sys.argv else staged
if '--mounted' in sys.argv:assert candidate==staged and 'const SLAB_ROWS: usize = 128;' in candidate
else:assert old==live
edge=(root/'raster-crossing-sweep-candidate.rs').read_text();driver=(root/'raster-crossing-sweep-driver.rs').read_text();code=driver.replace('// @SOURCE@','\n'.join([subrows,types,rect,edge,'impl Picture {',old,candidate,'}']))
with tempfile.TemporaryDirectory(prefix='raster-sweep-',dir=root/'🗑️generated') as d:
 d=Path(d);source=d/'main.rs';source.write_text(code)
 for target in ['native','wasi']:
  exe=d/('test' if target=='native' else 'test.wasm');cmd=['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=2','-A','warnings',str(source),'-o',str(exe)]
  if target=='wasi':cmd[5:5]=['--target','wasm32-wasip2']
  subprocess.run(cmd,check=True,timeout=60)
  runner=[str(exe)] if target=='native' else ['node','node_modules/@bytecodealliance/jco/dist/jco.js','run',str(exe),'--jco-dir',str(d/'jco')]
  out=subprocess.run(runner,check=True,capture_output=True,text=True,timeout=60).stdout;print(target,out.strip(),flush=True)
  assert 'aligned='+json.loads((root/'raster-crossing-sweep-law.json').read_text())['coverage'] in out
 law=json.loads((root/'raster-crossing-sweep-law.json').read_text());paths=''.join(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#000"/>' for x,y,w,h in law['rectangles']);doc=fitz.open(stream=f'<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4">{paths}</svg>'.encode(),filetype='svg');pdf=fitz.open(stream=doc.convert_to_pdf(),filetype='pdf');pix=pdf[0].get_pixmap(alpha=False);bits=''.join('1' if pix.samples[i*pix.n]<128 else '0' for i in range(16));assert bits==law['coverage'],bits;print('MuPDF aligned-rectangle coverage agrees',bits)
