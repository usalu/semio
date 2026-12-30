from pathlib import Path
from io import BytesIO
import sys, subprocess, tempfile, json
root=Path(__file__).parent
for site in (root/'🗑️generated'/'oracle-venv').glob('lib/python*/site-packages'):sys.path.insert(0,str(site))
import fitz
from PIL import Image
source=Path('🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🦀️.rs').read_text()
source='\n'.join(line.replace(',semio_framework_value::RetireOwned','') for line in source.splitlines() if not line.startswith('//!') and line.strip()!='#[derive(semio_framework_value::RetireOwned)]')
baseline=source
def change(old,new):
 global source
 assert source.count(old)==1,(old,source.count(old))
 source=source.replace(old,new)
change('pub struct JpegDecodeInput {pub data:Vec<u8>',"pub struct JpegDecodeInput<'a> {pub data:&'a dyn ByteReadSource")
change('#[derive(Debug)]\npub struct JpegDecodeInput', 'pub struct JpegDecodeInput')
change('pub struct JpegDecodeJob {',"pub struct JpegDecodeJob<'a> {")
change('pub input:JpegDecodeInput,',"pub input:JpegDecodeInput<'a>,")
change('impl JpegDecodeJob {',"impl<'a> JpegDecodeJob<'a> {")
change('pub fn new(input:JpegDecodeInput)->Result<Self,(JpegDecodeError,JpegDecodeInput)>',"pub fn new(input:JpegDecodeInput<'a>)->Result<Self,(JpegDecodeError,JpegDecodeInput<'a>)>")
change('input.data[..2]!=[255,216]','input.data.byte_at(0)!=Some(255)||input.data.byte_at(1)!=Some(216)')
source=source.replace('self.input.data.len()','self.input.data.byte_len()').replace('input.data.len()','input.data.byte_len()')
change('pub fn source(&self)->&[u8]{&self.input.data}',"pub fn source(&self)->&dyn ByteReadSource{self.input.data}")
change('let source=&self.input.data[self.at.min(self.input.data.byte_len())..];if source.len()<2{remaining.max(1)as u64}else if source[0]!=255{1}else if matches!(source[1],255|217|0|208..=216){2}else if source.len()<4{remaining.max(1)as u64}else{let header = match source[1]', 'let first=self.input.data.byte_at(self.at);let second=self.input.data.byte_at(self.at.saturating_add(1));if remaining<2{remaining.max(1)as u64}else if first!=Some(255){1}else if matches!(second,Some(255|217|0|208..=216)){2}else if remaining<4{remaining.max(1)as u64}else{let header = match second.unwrap()')
change('*self.input.data.get(self.at).ok_or_else(||invalid("Truncated JPEG source"))?', 'self.input.data.byte_at(self.at).ok_or_else(||invalid("Truncated JPEG source"))?')
change('let payload = &self.input.data[self.at..self.end];','let prefix = |bytes:&[u8]| bytes.iter().enumerate().all(|(i,b)|self.input.data.byte_at(self.at+i)==Some(*b));')
change('payload.starts_with(b"JFIF\\0")','prefix(b"JFIF\\0")')
change('payload.starts_with(b"Adobe")','prefix(b"Adobe")')
change('payload[11] as i8','self.input.data.byte_at(self.at+11).expect("validated Adobe extent") as i8')
owned='--owned' in sys.argv
loaned='--loaned' in sys.argv or owned
costed='--costed' in sys.argv or loaned
if costed:
 change("pub max_pixels:usize", "pub source_depth:usize,pub max_pixels:usize")
 change("#[doc(hidden)] pub input:JpegDecodeInput<'a>,", "#[doc(hidden)] pub input:JpegDecodeInput<'a>,source_reads:std::cell::Cell<u64>,")
 change('Ok(Self{input,phase:', 'Ok(Self{input,source_reads:std::cell::Cell::new(0),phase:')
 change('pub fn next_depth_demand(&self)->usize{usize::from(self.phase!="complete"&&self.phase!="transferred")}', 'pub fn next_depth_demand(&self)->usize{if matches!(self.phase,"markers"|"tables"|"entropy"){self.input.source_depth.max(1)}else{usize::from(self.phase!="complete"&&self.phase!="transferred")}}')
 old='"markers"=>{let first=self.input.data.byte_at(self.at);let second=self.input.data.byte_at(self.at.saturating_add(1));if remaining<2{remaining.max(1)as u64}else if first!=Some(255){1}else if matches!(second,Some(255|217|0|208..=216)){2}else if remaining<4{remaining.max(1)as u64}else{let header = match second.unwrap() {192|194=>19,218=>14,221=>6,224=>9,238=>16,_=>4};header.min(remaining)as u64}},'
 change(old,'"markers"=>remaining.min(19).max(1) as u64,')
 change('let remaining=self.input.data.byte_len().saturating_sub(self.at);match self.phase{', 'let remaining=self.input.data.byte_len().saturating_sub(self.at);let quote=match self.phase{')
 change('"transform"=>if self.transform_component==self.component_count{1}else{64},_=>1\n  }\n }', '"transform"=>if self.transform_component==self.component_count{1}else{64},_=>1\n  };if matches!(self.phase,"markers"|"tables"|"entropy"){quote.saturating_add(quote.saturating_add(1).saturating_mul(self.input.source_depth as u64))}else{quote}\n }')
 change('if grant.maximum_depth<1||copy>', 'if grant.maximum_depth<self.next_depth_demand()||copy>')
 change('let before=self.retained_capacity_bytes();let at=self.at;let result=self.step();', 'let before=self.retained_capacity_bytes();let at=self.at;self.source_reads.set(0);let result=self.step();')
 change('let performed=match result{Ok(units)=>units,Err(_)=>self.read_since(at)};', 'let performed=match result{Ok(units)=>units,Err(_)=>self.read_since(at)}+self.source_reads.get().saturating_mul(self.input.source_depth as u64);')
 change('fn byte(&mut self)->Result<u8,JpegDecodeError>{let value=self.input.data.byte_at(self.at)', 'fn read_source(&self,at:usize)->Option<u8>{self.source_reads.set(self.source_reads.get().saturating_add(1));self.input.data.byte_at(at)}\n fn byte(&mut self)->Result<u8,JpegDecodeError>{let value=self.read_source(self.at)')
 change('self.input.data.byte_at(self.at+i)==Some(*b)', 'self.read_source(self.at+i)==Some(*b)')
 change('self.input.data.byte_at(self.at+11).expect', 'self.read_source(self.at+11).expect')
if loaned:
 import importlib.util
 spec=importlib.util.spec_from_file_location('jpeg_loaned_transform',root/'jpeg-loaned-transform.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module);source=module.transform(source)
 if owned:source=module.qualify(source)
trait_source=Path('🧰️framework/🔨️modules/🌱️value/📦️paged/📖️read/🎟️.rs').read_text()
trait_source='\n'.join(line for line in trait_source.splitlines() if not line.startswith('//!'))
if owned:
 identity=Path('🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/🎟️source-turn/🦀️.rs').read_text().split('#[cfg(test)]')[0];identity='\n'.join(line for line in identity.splitlines() if not line.startswith('//!'));trait_source+='\nmod source_identity {\n'+identity+'\n}\nuse source_identity::{OriginalSourceTurn,OriginalSourceTurnIdentity,OriginalSourceTurnIssuer};'
shim=(root/'jpeg-core-test-shim.rs').read_text();driver=(root/'jpeg-borrowed-paged-driver.rs').read_text();baseline_driver=driver
if costed:
 driver=driver.replace('data:source,max_pixels','data:source,source_depth:5,max_pixels').replace('maximum_depth:1,','maximum_depth:16,')
 driver=driver.replace('let mut room=quota;let mut effect=', 'let needed=job.next_depth_demand();if needed>1{let mut room=quota;let mut denied=RetainedAllocationEffect{allowance:&mut room,grant:semio_framework_value::Grant{maximum_items:1,maximum_depth:needed-1,maximum_copy_bytes:8192,maximum_capacity_bytes:capacity},actual:None};let before=job.progress();let (same,receipt)=job.advance(&mut denied).unwrap();assert_eq!(before,same);assert_eq!(receipt.copied_items,0);}let mut room=quota;let mut effect=')
 driver=driver.replace('fn main(){', 'fn main(){let bad=vec![255,216,255,218];let input=JpegDecodeInput{data:&bad,source_depth:5,max_pixels:100,max_bytes:1024,max_segments:256,max_working_bytes:1024};let mut job=JpegDecodeJob::new(input).unwrap_or_else(|_|panic!(\"contract\"));let quote=job.next_work_unit_demand();let mut room=quote;let mut e=RetainedAllocationEffect{allowance:&mut room,grant:semio_framework_value::Grant{maximum_items:1,maximum_depth:16,maximum_copy_bytes:8192,maximum_capacity_bytes:0},actual:None};assert!(matches!(job.advance(&mut e),Err(JpegDecodeError::Invalid(_))));assert!(job.progress().work<=quote);')

if loaned:driver=(root/('jpeg-owned-source-driver.rs' if owned else 'jpeg-loaned-driver.rs')).read_text()

with tempfile.TemporaryDirectory(prefix='jpeg-paged-borrowed-',dir=root/'🗑️generated') as d:
 d=Path(d);rs=d/'main.rs';exe=d/'test';rs.write_text(shim+'\n'+trait_source+'\n'+source+'\n'+driver)
 subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=1','-A','warnings',str(rs),'-o',str(exe)],check=True)
 baseline_driver=baseline_driver[baseline_driver.index('fn run('):];baseline_driver=baseline_driver.replace('source:&dyn ByteReadSource','source:&[u8]').replace('data:source,max_pixels','data:source.to_vec(),max_pixels');baseline_driver=baseline_driver[:baseline_driver.index('fn main()')]+"fn main(){let args:Vec<_>=std::env::args_os().collect();let data=std::fs::read(&args[1]).unwrap();let (pixels,work,calls)=run(&data);std::fs::write(&args[2],pixels).unwrap();println!(\"work={} turns={}\",work,calls);}";basefile=d/'baseline.rs';baseexe=d/'baseline';basefile.write_text(shim+'\n'+baseline+'\n'+baseline_driver);subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=1','-A','warnings',str(basefile),'-o',str(baseexe)],check=True)
 width=96;height=96;raw=bytes(c for y in range(height) for x in range(width) for c in ((x*13+y*7+x*y%47)%256,(x*3+y*17+x*y%29)%256,(x*19+y*5+x*y%71)%256))
 stream=BytesIO();Image.frombytes('RGB',(width,height),raw).save(stream,format='JPEG',quality=87,subsampling=0,restart_marker_blocks=2);data=stream.getvalue()
 def pos(marker):
  needle=bytes((255,marker));v=data.find(needle);assert v>=0,hex(marker);return v
 targets={'marker-prefix':pos(219),'jfif-prefix':pos(224)+6,'dqt-length':pos(219)+2,'dqt-payload':pos(219)+5,'sof-length':pos(192)+2,'sof-payload':pos(192)+6,'dht-length':pos(196)+2,'dht-payload':pos(196)+5,'sos-length':pos(218)+2,'sos-payload':pos(218)+5,'stuffed':pos(0),'restart':min(pos(i) for i in range(208,216) if bytes((255,i)) in data)}
 variants={'base':data,'large-app':data[:2]+b'\xff\xe1'+(60002).to_bytes(2,'big')+b'*'*60000+data[2:]}
 for name,offset in targets.items():
  padding=(4095-offset-4)%4096
  variants[name]=data[:2]+b'\xff\xfe'+(padding+2).to_bytes(2,'big')+bytes(padding)+data[2:]
  assert (offset+padding+4)%4096==4095
 adobe=b'\xff\xee'+(14).to_bytes(2,'big')+b'Adobe'+bytes(6)+b'\x01';padding=(4095-(2+4+3)-4)%4096;variants['adobe-prefix']=data[:2]+b'\xff\xfe'+(padding+2).to_bytes(2,'big')+bytes(padding)+adobe+data[2:];assert (2+4+padding+4+3)%4096==4095
 ref=fitz.Pixmap(data);assert (ref.width,ref.height,ref.n)==(width,height,3)
 for name,jpeg in variants.items():
  pix=fitz.Pixmap(jpeg);assert pix.samples==ref.samples
  jpg=d/'fixture.jpg';out=d/'pixels.rgba';jpg.write_bytes(jpeg);r=subprocess.run([str(exe),str(jpg),str(out)],capture_output=True,text=True,check=True)
  pixels=out.read_bytes();baseline_out=d/'baseline.rgba';base_run=subprocess.run([str(baseexe),str(jpg),str(baseline_out)],capture_output=True,text=True,check=True);assert pixels==baseline_out.read_bytes();assert costed or r.stdout.strip().endswith(base_run.stdout.strip());assert pixels[3::4]==b'\xff'*(width*height);actual=bytes(c for i,c in enumerate(pixels) if i%4!=3);diff=[abs(a-b) for a,b in zip(actual,ref.samples,strict=True)];assert max(diff)<=3,(name,max(diff));print(json.dumps({'case':name,'maxDelta':max(diff),'run':r.stdout.strip()}),flush=True)
