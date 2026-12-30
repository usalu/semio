from pathlib import Path
from io import BytesIO
import sys,subprocess,tempfile,json
root=Path(__file__).parent
for site in (root/'🗑️generated'/'oracle-venv').glob('lib/python*/site-packages'):sys.path.insert(0,str(site))
import fitz
from PIL import Image
source=Path('🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🦀️.rs').read_text()
source='\n'.join(line.replace(',semio_framework_value::RetireOwned','') for line in source.splitlines() if not line.startswith('//!') and line.strip()!='#[derive(semio_framework_value::RetireOwned)]')
def extract(data,key):
 assert data.count(key)==1,(key,data.count(key));a=data.index(key);b=data.index('{',a);depth=0
 for i in range(b,len(data)):
  if data[i]=='{':depth+=1
  elif data[i]=='}':
   depth-=1
   if depth==0:return data[a:i+1]
 raise ValueError(key)
if '--cosine' in sys.argv:
 import importlib.util
 spec=importlib.util.spec_from_file_location('cosine',root/'jpeg-idct-cosine-transform.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module);live=source
 if 'let mut cosine=[0.0f64;64]' in live:source=module.restore(live)
 original_transform=extract(source,'fn transform_step(');optimized=module.optimize(original_transform)
 if live!=source:assert extract(live,'fn transform_step(')==optimized
 transform=optimized+'\n'+original_transform.replace('fn transform_step(', 'fn reference_transform_step(', 1)
else:transform=extract(source,'fn transform_step(')
stage=(root/'jpeg-idct-actual-stage.rs').read_text().replace('//! 🧪 Extracted transform witness; allocation and effect grants are test models.','').replace('// @TRANSFORM@',transform)
pages=Path('🧰️framework/🔨️modules/🌱️value/📋️list/🦀️.rs').read_text();keys=['fn page_items(&self)','fn height(&self)','fn slot(index: usize, height: usize)','pub fn next_get_depth_demand(&self,index:usize)','pub fn get_source_work_demand(&self,index:usize)','pub fn get_source_step(&self,index:usize,maximum:u64)','pub fn get_mut_source_step(&mut self,index:usize,maximum:u64)']
page_source='\n'.join([extract(pages,'enum Page<T>'),extract(pages,'pub struct PagedList<T, const N: usize>'),'impl<T,const N:usize> PagedList<T,N>{',*(extract(pages,k) for k in keys),'}']);page_shim=(root/'jpeg-idct-page-shim.rs').read_text().replace('// @EXTRACT_PAGES@',page_source)
needle='"transform"=>self.transform_step()';assert source.count(needle)==1;instrumented=source.replace(needle,'"transform"=>self.witness_transform_step()')
shim=(root/'jpeg-core-test-shim.rs').read_text();driver=(root/'jpeg-extended-driver.rs').read_text();counts='static TRANSFORMS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);static MAX_WORK:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);static MAX_DEPTH:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);'
driver_instrumented=driver.replace('return\n                }','println!("transforms={} max_write_work={} max_depth={}",TRANSFORMS.load(std::sync::atomic::Ordering::Relaxed),MAX_WORK.load(std::sync::atomic::Ordering::Relaxed),MAX_DEPTH.load(std::sync::atomic::Ordering::Relaxed));return\n                }');assert driver_instrumented!=driver
with tempfile.TemporaryDirectory(prefix='jpeg-idct-actual-',dir=root/'🗑️generated') as d:
 d=Path(d);exe=d/'stage';base=d/'base';(d/'stage.rs').write_text(shim+'\n'+page_shim+'\n'+instrumented+'\n'+stage+'\n'+counts+'\n'+driver_instrumented);(d/'base.rs').write_text(shim+'\n'+source+'\n'+driver)
 for file,out in [('stage.rs',exe),('base.rs',base)]:subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=1','-A','warnings',str(d/file),'-o',str(out)],check=True)
 if '--cosine' in sys.argv:
  subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--edition=2021','--target','wasm32-wasip2','--emit=metadata','--crate-type=lib','-A','warnings',str(d/'stage.rs'),'-o',str(d/'stage.rmeta')],check=True)
  random_source=shim+'\n'+page_shim+'\n'+source+'\n'+stage+'\n'+counts+'\n'+(root/'jpeg-idct-cosine-random.rs').read_text();(d/'random.rs').write_text(random_source);subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=3','-A','warnings',str(d/'random.rs'),'-o',str(d/'random')],check=True);subprocess.run([str(d/'random')],check=True)
 cases=0
 for gray in [True,False]:
  for progressive in [False,True]:
   for sampling in ([0] if gray else [0,2]):
    for w,h in [(17,19),(73,65)]:
     raw=bytes(c for y in range(h) for x in range(w) for c in ((x*13+y*7+(x*y)%47)%256,(x*3+y*17+(x*y)%29)%256,(x*19+y*5+(x*y)%71)%256));image=Image.frombytes('RGB',(w,h),raw);image=image.convert('L') if gray else image;stream=BytesIO();image.save(stream,format='JPEG',quality=87,subsampling=sampling,progressive=progressive,restart_marker_blocks=2);data=stream.getvalue();(d/'in.jpg').write_bytes(data)
     staged=subprocess.run([str(exe),str(d/'in.jpg'),str(d/'stage.rgba')],capture_output=True,text=True,check=True);subprocess.run([str(base),str(d/'in.jpg'),str(d/'base.rgba')],capture_output=True,text=True,check=True);a=(d/'stage.rgba').read_bytes();assert a==(d/'base.rgba').read_bytes();pix=fitz.Pixmap(data);assert (pix.width,pix.height)==(w,h);ref=pix.samples if pix.n==3 else bytes(v for v in pix.samples for _ in range(3));rgb=bytes(a[i] for i in range(len(a)) if i%4!=3);diff=max(abs(x-y) for x,y in zip(rgb,ref,strict=True));
     if gray or sampling==0:assert diff<=3,(gray,progressive,sampling,w,h,diff)
     assert 'transforms=0 ' not in staged.stdout
     if w==73:assert 'max_depth=2' in staged.stdout,staged.stdout
     print(json.dumps({'gray':gray,'progressive':progressive,'sampling':sampling,'size':[w,h],'mupdfMax':diff,'counts':staged.stdout.strip()}),flush=True);cases+=1
 print('cases',cases)
