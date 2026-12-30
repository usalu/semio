"""🧪️ Adapt the isolated JPEG streaming draft to an explicitly requested retained band."""
from pathlib import Path

root = Path(__file__).parent / "🗑️generated" / "jpeg-band-draft"
p = root / "decoder.rs"
s = p.read_text()
pairs = [
('streaming:bool,band:usize\n}', 'streaming:bool,band:usize,band_requested:bool,band_released:bool\n}'),
('streaming:false,band:0}', 'streaming:false,band:0,band_requested:false,band_released:false}'),
(' pub fn new(input:JpegDecodeInput)', ''' /// 🌊️ Requests one funded sequential output band before decoding begins.
 pub fn banded(&mut self)->Result<(),JpegDecodeError>{
  self.check()?;
  if self.work!=0||self.paged_output.is_some()||self.band_requested{return Err(invalid("JPEG band mode must be selected before decoding"))}
  self.band_requested=true;Ok(())
 }
 /// 🖼️ Borrows the current completed band until it is resumed.
 pub fn band(&self)->Option<(usize,&[u8])>{
  if self.check().is_err()||!self.band_ready(){return None}
  let top=self.band_top();let length=(self.pixel_limit()-top*self.output_width())*4;
  Some((top,&self.image.pixels[..length]))
 }
 /// ▶️ Releases a completed band for reuse.
 pub fn resume(&mut self)->Result<(),JpegDecodeError>{
  self.check()?;if !self.band_ready(){return Err(invalid("JPEG has no completed band"))}
  self.band_released=true;Ok(())
 }
 fn band_top(&self)->usize{self.band*if self.scan_count==1{self.points}else{self.vmax*self.points}}
 fn band_ready(&self)->bool{self.band_requested&&!self.band_released&&self.streaming&&self.band!=usize::MAX&&self.phase=="pixels"&&self.pixels==self.pixel_limit()}
 fn output_buffer_bytes(&self)->usize{if self.band_requested{self.output_width()*self.output_height().min(self.vmax*self.points)*4}else{self.output_pixels()*4}}
 pub fn new(input:JpegDecodeInput)'''),
('if matches!(self.phase,"complete"|"transferred")||self.last_items!=0&&!continue_work()', 'if matches!(self.phase,"complete"|"transferred")||self.band_ready()||self.last_items!=0&&!continue_work()'),
('pub fn result(&self)->Result<&RasterImage,JpegDecodeError>{self.check()?;', 'pub fn result(&self)->Result<&RasterImage,JpegDecodeError>{self.check()?;if self.band_requested{return Err(invalid("JPEG band mode has no whole-picture result"))}'),
('self.streaming=!self.progressive&&self.paged_output.is_none()&&self.scan_count==self.component_count;let mut full=self.output_pixels()*4;', 'self.streaming=self.band_requested&&!self.progressive&&self.paged_output.is_none()&&self.scan_count==self.component_count;if self.band_requested&&!self.streaming{return Err(JpegDecodeError::Unsupported("JPEG band mode requires a single sequential scan"))}let mut full=self.output_pixels()*4;'),
('fn start_scan(&mut self)->Result<(),JpegDecodeError>{', 'fn start_scan(&mut self)->Result<(),JpegDecodeError>{\n  if self.band_requested&&self.scanned{return Err(JpegDecodeError::Unsupported("JPEG band mode requires a single sequential scan"))}'),
('self.working_bytes+=c.cols*if marker==194{c.rows}else{c.v}*64*5;', 'self.working_bytes+=c.cols*if self.band_requested&&marker!=194{c.v}else{c.rows}*64*5;'),
('self.working_bytes+=self.output_pixels()*4;', 'self.working_bytes+=if self.band_requested{self.output_buffer_bytes()}else{self.width*self.height*4};'),
('if self.streaming&&self.band!=usize::MAX&&self.pixels==self.pixel_limit(){self.next_band();return Ok(())}', 'if self.streaming&&self.band!=usize::MAX&&self.pixels==self.pixel_limit(){self.next_band();self.band_released=false;return Ok(())}'),
('let at=self.pixels*4;self.image.pixels[at..at+4]', 'let at=(self.pixels-self.band_top()*self.output_width()*usize::from(self.band_requested))*4;self.image.pixels[at..at+4]'),
]
for a,b in pairs:
    assert s.count(a) == 1, (a, s.count(a))
    s = s.replace(a,b)
s = s.replace('self.output_pixels()*4-self.image.pixels.len()', 'self.output_buffer_bytes()-self.image.pixels.len()')
s = s.replace('else{self.output_pixels()*4}}', 'else{self.output_buffer_bytes()}}')
s = s.replace('self.output_height()as u32,self.output_pixels()*4)', 'self.output_height()as u32,self.output_buffer_bytes())')
s = s.replace('let(points,bytes)=(self.points,self.output_pixels()*4);', 'let(points,bytes)=(self.points,self.output_buffer_bytes());')
s = s.replace('else{self.output_buffer_bytes()}}\n pub fn new', 'else{self.output_pixels()*4}}\n pub fn new')
p.write_text(s)
p = root / "batch.rs"
s = p.read_text()
a = 'self.convert_span(self.pixels,&mut output[self.pixels*4..(self.pixels+count)*4]);self.pixels+=count;'
b = 'let at=(self.pixels-self.band_top()*width*usize::from(self.band_requested))*4;self.convert_span(self.pixels,&mut output[at..at+count*4]);self.pixels+=count;'
assert s.count(a) == 1
p.write_text(s.replace(a,b))
