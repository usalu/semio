from pathlib import Path
from io import BytesIO
import sys,subprocess,tempfile,json
root=Path(__file__).parent
for site in (root/'🗑️generated'/'oracle-venv').glob('lib/python*/site-packages'):sys.path.insert(0,str(site))
import fitz
from PIL import Image
source=Path('🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🦀️.rs').read_text()
source='\n'.join(line.replace(',semio_framework_value::RetireOwned','') for line in source.splitlines() if not line.startswith('//!') and line.strip()!='#[derive(semio_framework_value::RetireOwned)]')
def extract(key):
 assert source.count(key)==1,(key,source.count(key));a=source.index(key);b=source.index('{',a);depth=0
 for i in range(b,len(source)):
  if source[i]=='{':depth+=1
  elif source[i]=='}':
   depth-=1
   if depth==0:return source[a:i+1]
 raise ValueError(key)
methods='\n'.join(extract('fn '+name+'(') for name in ['byte','read_bit','read_bits','receive','symbol','refine','decode_block'])
pages=Path('🧰️framework/🔨️modules/🌱️value/📋️list/🦀️.rs').read_text()
def extract_page(key):
 assert pages.count(key)==1,(key,pages.count(key));a=pages.index(key);b=pages.index('{',a);depth=0
 for i in range(b,len(pages)):
  if pages[i]=='{':depth+=1
  elif pages[i]=='}':
   depth-=1
   if depth==0:return pages[a:i+1]
 raise ValueError(key)
page_methods=['fn page_items(&self)','fn height(&self)','fn slot(index: usize, height: usize)','pub fn next_get_depth_demand(&self,index:usize)','pub fn get_source_work_demand(&self,index:usize)','pub fn get_source_step(&self,index:usize,maximum:u64)','pub fn get_mut_source_step(&mut self,index:usize,maximum:u64)']
page_source='\n'.join([extract_page('enum Page<T>'),extract_page('pub struct PagedList<T, const N: usize>'),'impl<T,const N:usize> PagedList<T,N>{',*map(extract_page,page_methods),'}'])
page_shim=(root/'jpeg-entropy-actual-page-shim.rs').read_text().replace('// @EXTRACT_PAGES@',page_source)
stage=(root/'jpeg-entropy-actual-stage.rs').read_text().replace('//! 🧪 Snapshot harness for the exact extracted JPEG entropy methods, not a paid production owner.','').replace('// @ENTROPY_METHODS@',methods)
needle='self.decode_block(index,block)?;self.blocks+=1;'
assert source.count(needle)==1
replacement="""let before=BlockSnapshot::capture(self,index,block);let (staged_result,after)={let mut staged=BlockStage::from_job(self,index,block);let result=staged.decode_block(index,0);(result,staged.snapshot(&before,index))};if let Err(error)=staged_result{let actual=self.decode_block(index,block);assert_eq!(actual,Err(error));assert_eq!(after,BlockSnapshot::capture(self,index,block));eprintln!("staged-error-matched");return Err(error)}let mut pending=PendingBlock{value:Some(after)};let mut host=before.clone();let mut plane=witness_plane(before.block);let location=16*16;let ptr=plane.get_source_step(location,100).result.unwrap().unwrap() as *const [i32;64];let quote=plane.get_source_work_demand(location).unwrap()+1;let depth=plane.next_get_depth_demand(location).unwrap();let copy=std::mem::size_of::<BlockSnapshot>()+std::mem::size_of::<[i32;64]>();for denied in [CommitGrant{items:0,copy,depth,work:quote},CommitGrant{items:1,copy:copy-1,depth,work:quote},CommitGrant{items:1,copy,depth:depth-1,work:quote},CommitGrant{items:1,copy,depth,work:quote-1}]{assert!(!pending.commit(&mut plane,location,&mut host,denied));assert_eq!(host,before);let value=plane.get_source_step(location,100).result.unwrap().unwrap();assert_eq!(*value,before.block);assert_eq!(value as *const [i32;64],ptr);}assert!(pending.commit(&mut plane,location,&mut host,CommitGrant{items:1,copy,depth,work:quote}));assert!(!pending.commit(&mut plane,location,&mut host,CommitGrant{items:1,copy,depth,work:quote}));assert_eq!(*plane.get_source_step(location,100).result.unwrap().unwrap(),host.block);self.decode_block(index,block)?;assert_eq!(host,BlockSnapshot::capture(self,index,block));STAGED.fetch_add(1,std::sync::atomic::Ordering::Relaxed);if self.progressive{PROGRESSIVE.fetch_add(1,std::sync::atomic::Ordering::Relaxed);}self.blocks+=1;"""
instrumented=source.replace(needle,replacement)
needle='self.bits=0;self.bit_count=0;if self.byte()?!=255||self.byte()?!=208+self.restart_index'
assert instrumented.count(needle)==1
instrumented=instrumented.replace(needle,'RESTARTS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);'+needle)
shim=(root/'jpeg-core-test-shim.rs').read_text();driver=(root/'jpeg-extended-driver.rs').read_text()
counts='static STAGED:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);static PROGRESSIVE:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);static RESTARTS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);'
driver_instrumented=driver.replace('return\n                }','println!("stage={} progressive={} restarts={}",STAGED.load(std::sync::atomic::Ordering::Relaxed),PROGRESSIVE.load(std::sync::atomic::Ordering::Relaxed),RESTARTS.load(std::sync::atomic::Ordering::Relaxed));return\n                }')
assert driver_instrumented!=driver
with tempfile.TemporaryDirectory(prefix='jpeg-entropy-actual-',dir=root/'🗑️generated') as d:
 d=Path(d);exe=d/'stage';base=d/'base';(d/'stage.rs').write_text(shim+'\n'+page_shim+'\n'+instrumented+'\n'+stage+'\n'+counts+'\n'+driver_instrumented);(d/'base.rs').write_text(shim+'\n'+source+'\n'+driver)
 for file,out in [('stage.rs',exe),('base.rs',base)]:subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=1','-A','warnings',str(d/file),'-o',str(out)],check=True)
 cases=0
 for gray in [True,False]:
  for progressive in [False,True]:
   for sampling in ([0] if gray else [0,2]):
    for w,h in [(17,19),(65,49)]:
     raw=bytes(c for y in range(h) for x in range(w) for c in ((x*13+y*7+(x*y)%47)%256,(x*3+y*17+(x*y)%29)%256,(x*19+y*5+(x*y)%71)%256));image=Image.frombytes('RGB',(w,h),raw);image=image.convert('L') if gray else image;stream=BytesIO();image.save(stream,format='JPEG',quality=87,subsampling=sampling,progressive=progressive,restart_marker_blocks=2);data=stream.getvalue();(d/'in.jpg').write_bytes(data)
     staged=subprocess.run([str(exe),str(d/'in.jpg'),str(d/'stage.rgba')],capture_output=True,text=True,check=True);subprocess.run([str(base),str(d/'in.jpg'),str(d/'base.rgba')],capture_output=True,text=True,check=True);a=(d/'stage.rgba').read_bytes();assert a==(d/'base.rgba').read_bytes();pix=fitz.Pixmap(data);assert (pix.width,pix.height)==(w,h);ref=pix.samples if pix.n==3 else bytes(v for v in pix.samples for _ in range(3));rgb=bytes(a[i] for i in range(len(a)) if i%4!=3);diff=max(abs(x-y) for x,y in zip(rgb,ref,strict=True));
     if gray or sampling==0:assert diff<=3,(gray,progressive,sampling,w,h,diff)
     assert 'stage=0 ' not in staged.stdout
     if progressive:assert 'progressive=0 ' not in staged.stdout
     assert 'restarts=0' not in staged.stdout
     print(json.dumps({'gray':gray,'progressive':progressive,'sampling':sampling,'size':[w,h],'mupdfMax':diff,'counts':staged.stdout.strip()}),flush=True);cases+=1
 print('cases',cases)
 stream=BytesIO();Image.new('RGB',(32,32),(37,129,213)).save(stream,format='JPEG',quality=87,subsampling=0);valid=stream.getvalue();mark=valid.index(b'\xff\xda');length=int.from_bytes(valid[mark+2:mark+4],'big');entropy=mark+2+length
 for offset in [0,1,2,4,8]:
  (d/'in.jpg').write_bytes(valid[:entropy+offset]);staged=subprocess.run([str(exe),str(d/'in.jpg'),str(d/'stage.rgba')],capture_output=True,text=True);original=subprocess.run([str(base),str(d/'in.jpg'),str(d/'base.rgba')],capture_output=True,text=True);assert staged.returncode==original.returncode==1;assert 'staged-error-matched' in staged.stderr;assert staged.stderr.replace('staged-error-matched\n','')==original.stderr;print('matched truncated entropy offset',offset,flush=True)

