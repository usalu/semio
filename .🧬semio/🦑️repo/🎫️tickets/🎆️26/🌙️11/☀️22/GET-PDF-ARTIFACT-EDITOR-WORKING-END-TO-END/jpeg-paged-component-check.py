from pathlib import Path
from io import BytesIO
from PIL import Image
from pypdf import PdfReader
import fitz,subprocess,sys,json
root=Path(__file__).parent
law=json.loads((root/'jpeg-paged-component-vectors.json').read_text())
assert (law['workFuel'],law['maximumBackingBytes'],law['componentPageBytes'])==(4096,1048576,4096)
state=root/'🗑️generated'/'jpeg-paged-component'
state.mkdir(parents=True,exist_ok=True)
source=Path('🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🦀️.rs').read_text()
source='\n'.join(line.replace(',semio_framework_value::RetireOwned','') for line in source.splitlines() if not line.startswith('//!') and line.strip()!='#[derive(semio_framework_value::RetireOwned)]')
original=source
def change(old,new):
 global source
 assert source.count(old)==1,old
 source=source.replace(old,new)
change('coefficients:Vec<[i32;64]>,samples:Vec<u8>', 'coefficients:ComponentPages<[i32;64]>,samples:ComponentPages<u8>')
change('coefficients:Vec::new(),samples:Vec::new()', 'coefficients:ComponentPages::new(),samples:ComponentPages::new()')
start=source.index(' pub fn next_capacity_byte_demand(&self)->usize{')
end=source.index(' pub fn next_release_byte_demand',start)
source=source[:start]+''' pub fn next_capacity_byte_demand(&self)->usize{if self.phase!="allocate"{return 0;}if self.allocate_at<self.component_count*2{let c=&self.components[self.allocate_at/2];if self.allocate_at%2==0{c.coefficients.next_allocation(c.cols*c.rows)}else{c.samples.next_allocation(c.cols*c.rows*64)}}else{self.width*self.height*4}}\n'''+source[end:]
change('component.coefficients.capacity()*size_of::<[i32;64]>()+component.samples.capacity()', 'component.coefficients.allocated_bytes()+component.samples.allocated_bytes()')
start=source.index(' fn allocate_step(&mut self)->Result<(),JpegDecodeError>{')
end=source.index(' fn initialize_step',start)
source=source[:start]+''' fn allocate_step(&mut self)->Result<(),JpegDecodeError>{
  if self.allocate_at<self.component_count*2{let c=&mut self.components[self.allocate_at/2];let done=if self.allocate_at%2==0{c.coefficients.reserve_one(c.cols*c.rows)}else{c.samples.reserve_one(c.cols*c.rows*64)}.map_err(|_|invalid("JPEG page allocation refused"))?;if done{self.allocate_at+=1;}return Ok(());}
  self.image.width=self.width as u32;self.image.height=self.height as u32;self.image.pixels.try_reserve_exact(self.width*self.height*4).map_err(|_|invalid("JPEG output allocation refused"))?;self.phase="initialize";Ok(())
 }\n'''+source[end:]
shim=(root/'jpeg-core-test-shim.rs').read_text().replace('#[derive(Default)]\n        pub struct RetainedCloneProgress', '#[derive(Default,Debug,PartialEq,Eq)]\n        pub struct RetainedCloneProgress')
code=state/'paged.rs';code.write_text(shim+'\n'+(root/'jpeg-paged-component-store.rs').read_text()+'\n'+source+'\n'+(root/'jpeg-paged-component-driver.rs').read_text())
exe=state/('paged.exe' if sys.platform=='win32' else 'paged')
rustc=['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-A','warnings',str(code)]
subprocess.run(rustc+['--target','wasm32-wasip2','--crate-type=lib','--emit=metadata','-o',str(state/'paged.rmeta')],check=True)
subprocess.run(rustc+['-O','-o',str(exe)],check=True)
baseline=state/'baseline.rs';baseline.write_text(shim+'\n'+original+'\n'+(root/'jpeg-extended-driver.rs').read_text())
core=state/('baseline.exe' if sys.platform=='win32' else 'baseline')
subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-O','-A','warnings',str(baseline),'-o',str(core)],check=True)
for w,h in law['pairedDimensions']:
 rgb=bytes(c for y in range(h) for x in range(w) for c in ((x*13+y*7+(x*y)%47)%256,(x*3+y*17+(x*y)%29)%256,(x*19+y*5+(x*y)%71)%256))
 for progressive in (False,True):
  out=BytesIO();Image.frombytes('RGB',(w,h),rgb).save(out,format='JPEG',quality=law['jpegQuality'],subsampling=law['subsampling'],progressive=progressive,restart_marker_blocks=law['restartMarkerBlocks'])
  data=out.getvalue();(state/'in.jpg').write_bytes(data)
  subprocess.run([str(core),str(state/'in.jpg'),str(state/'old.rgba')],check=True,stdout=subprocess.DEVNULL)
  subprocess.run([str(exe),str(state/'in.jpg'),str(state/'new.rgba')],check=True)
  assert (state/'old.rgba').read_bytes()==(state/'new.rgba').read_bytes()
  pix=fitz.Pixmap(data);assert (pix.width,pix.height)==(w,h)
  print('exact',w,h,'progressive',progressive,flush=True)
fixture=PdfReader(root/'🗑️generated'/'affordable-jpeg'/'fixture.pdf',strict=True)
image=next(v.get_object() for v in fixture.pages[0]['/Resources']['/XObject'].values() if v.get_object().get('/Subtype')=='/Image')
(state/'in.jpg').write_bytes(image._data)
subprocess.run([str(core),str(state/'in.jpg'),str(state/'old.rgba')],check=True,stdout=subprocess.DEVNULL)
subprocess.run([str(exe),str(state/'in.jpg'),str(state/'new.rgba')],check=True)
assert (state/'old.rgba').read_bytes()==(state/'new.rgba').read_bytes()
print('exact affordable PDF JPEG 257x193',flush=True)
assert law['largeDimensions'][0]*law['largeDimensions'][1]*4==law['largeContiguousRgbaBytes']
large=BytesIO();Image.new('RGB',tuple(law['largeDimensions']),(60,110,180)).save(large,format='JPEG',quality=87,subsampling=2,progressive=True)
(state/'in.jpg').write_bytes(large.getvalue())
subprocess.run([str(exe),str(state/'in.jpg'),str(state/'unused.rgba'),'components'],check=True)
