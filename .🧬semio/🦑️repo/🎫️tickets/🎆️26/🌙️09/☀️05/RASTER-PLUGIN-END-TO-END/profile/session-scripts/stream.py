import sys,pathlib
D=pathlib.Path(sys.argv[1])/'🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode'
def edit(rel,pairs):
    p=D/rel;t=p.read_text()
    for old,new,*n in pairs:
        n=n[0] if n else 1
        assert t.count(old)==n,(rel,old[:90],t.count(old));t=t.replace(old,new)
    p.write_text(t)
edit('🦀️.rs',[
 ('predictor:i32,bands:[i8;64]}','predictor:i32,bands:[i8;64],window:usize,held:usize,base:usize}'),
 ('predictor:0,bands:[-1;64]}}}','predictor:0,bands:[-1;64],window:0,held:0,base:0}}}'),
 ('adobe:-1,jfif:false,natural:Vec::new(),temporary:Vec::new()}','adobe:-1,jfif:false,natural:Vec::new(),temporary:Vec::new(),streaming:false,band:0}'),
 ('jfif:bool,natural:Vec<f64>,temporary:Vec<f64>\n}','jfif:bool,natural:Vec<f64>,temporary:Vec<f64>,streaming:bool,band:usize\n}'),
 ('self.working_bytes+=c.cols*c.rows*64*5;}self.working_bytes+=self.width*self.height*4;','self.working_bytes+=c.cols*if marker==194{c.rows}else{c.v}*64*5;}self.working_bytes+=self.output_pixels()*4;'),
 ('self.scanned=true;self.phase=if self.image.width==0{"allocate"}else{"entropy"};return Ok(())}','self.scanned=true;if self.image.width==0{self.hold_planes()?;}self.phase=if self.image.width==0{"allocate"}else{"entropy"};return Ok(())}'),
 ('c.coefficients.try_reserve_exact(c.cols*c.rows)','c.coefficients.try_reserve_exact(c.held)'),
 ('c.samples.try_reserve_exact(c.cols*c.rows*self.points*self.points)','c.samples.try_reserve_exact(c.held*self.points*self.points)'),
 ('if self.initialize_at%2==0{if c.coefficients.len()<c.cols*c.rows{c.coefficients.push([0;64]);return 1;}}else if c.samples.len()<c.cols*c.rows*points*points{let before=c.samples.len();c.samples.resize((before+64).min(c.cols*c.rows*points*points),0);',
  'if self.initialize_at%2==0{if c.coefficients.len()<c.held{c.coefficients.push([0;64]);return 1;}}else if c.samples.len()<c.held*points*points{let before=c.samples.len();c.samples.resize((before+64).min(c.held*points*points),0);'),
 ('64.min(c.cols*c.rows*self.points*self.points-c.samples.len())','64.min(c.held*self.points*self.points-c.samples.len())'),
 ('(c.cols*c.rows*self.points*self.points-c.samples.len()).min(64).max(1)as u64','(c.held*self.points*self.points-c.samples.len()).min(64).max(1)as u64'),
 ('c.cols*c.rows*if self.allocate_at%2==0{256}else{self.points*self.points}','c.held*if self.allocate_at%2==0{256}else{self.points*self.points}'),
 ('||self.at!=self.source_len(){return Err(invalid("Invalid JPEG end marker"));}self.phase="transform";return Ok(());}',
  '||self.at!=self.source_len(){return Err(invalid("Invalid JPEG end marker"));}if self.streaming{self.band=usize::MAX;self.phase="pixels";}else{self.phase="transform";}return Ok(());}'),
 (' fn pixel_step(&mut self)->Result<(),JpegDecodeError>{\n  ',' fn pixel_step(&mut self)->Result<(),JpegDecodeError>{\n  if self.streaming&&self.band!=usize::MAX&&self.pixels==self.pixel_limit(){self.next_band();return Ok(())}\n  '),
 ('"pixels" if self.pixels<self.output_pixels()=>','"pixels" if self.pixels<self.pixel_limit()=>'),
 (' fn transform_step(&mut self)->Result<u64,JpegDecodeError>{\n',
  ''' /// 🪟️ Chooses how many block rows of each component stay in memory. A sequential file whose one scan
 /// carries every component needs one row of minimum coded units: it is transformed and converted as it
 /// arrives. A progressive file, or one that scans its components apart, keeps every block.
 fn hold_planes(&mut self)->Result<(),JpegDecodeError>{
  self.streaming=!self.progressive&&self.paged_output.is_none()&&self.scan_count==self.component_count;let mut full=self.output_pixels()*4;
  for c in &mut self.components[..self.component_count]{c.window=if !self.streaming{c.rows}else if self.scan_count==1{1}else{c.v};c.held=c.cols*c.window;c.base=0;full+=c.cols*c.rows*64*5;}
  if !self.streaming&&!self.progressive&&full>self.input.max_working_bytes{return Err(invalid("JPEG working storage limit exceeded"));}Ok(())
 }
 /// 📏️ The minimum coded units of one held row.
 fn band_units(&self)->usize{if self.scan_count==1{self.components[self.scan[0]].actual_cols}else{self.mcus_x}}
 /// 🚧️ The pixels that can be converted now: the whole image, or the rows of the held band.
 fn pixel_limit(&self)->usize{
  if !self.streaming||self.band==usize::MAX{return self.output_pixels()}
  let rows=if self.scan_count==1{self.points}else{self.vmax*self.points};self.output_pixels().min((self.band+1)*rows*self.output_width())
 }
 /// ⏭️ Moves the held row down once its pixels are written.
 fn next_band(&mut self){
  self.band+=1;let(band,points)=(self.band,self.points);for c in &mut self.components[..self.component_count]{c.base=band*c.window*points;}self.phase="entropy";
 }
 fn transform_step(&mut self)->Result<u64,JpegDecodeError>{
'''),
])
edit('🎟️entropy.rs',[
 ('let block=if self.scan_count==1{self.unit/c.actual_cols*c.cols+self.unit%c.actual_cols}else{(self.unit/self.mcus_x*c.v+self.sub_block/c.h)*c.cols+self.unit%self.mcus_x*c.h+self.sub_block%c.h};',
  'let(row,column)=if self.scan_count==1{(self.unit/c.actual_cols,self.unit%c.actual_cols)}else{(self.unit/self.mcus_x*c.v+self.sub_block/c.h,self.unit%self.mcus_x*c.h+self.sub_block%c.h)};let block=row%c.window*c.cols+column;'),
 ('self.unit+=1;self.restart_units+=1;}}}','''self.unit+=1;self.restart_units+=1;}}
  if self.streaming&&self.sub_block==0&&self.scan_component==0&&(self.unit%self.band_units()==0||self.unit==self.units){self.phase="transform";self.transform_component=0;self.transform_block=0;self.transform_stage=0;self.transform_at=0;}
 }'''),
])
edit('📐️idct/🦀️.rs',[
 ('  self.transform_at=to;\n','  if self.streaming&&self.transform_stage==0&&to==total{c.coefficients[self.transform_block]=[0;64];}\n  self.transform_at=to;\n'),
 ('if self.transform_block==c.cols*c.rows{','if self.transform_block==c.held{'),
 ('(&c.samples[y*c.v/self.vmax*c.cols*self.points..],self.hmax/c.h)','(&c.samples[(y*c.v/self.vmax-c.base)*c.cols*self.points..],self.hmax/c.h)'),
])
edit('🏃️batch/🦀️.rs',[
 (' fn pixel_batch(&mut self,left:Left,batch:&mut Batch,continue_work:&mut dyn FnMut()->bool){\n  let width=self.output_width();\n  while self.pixels<self.output_pixels()&&',' fn pixel_batch(&mut self,left:Left,batch:&mut Batch,continue_work:&mut dyn FnMut()->bool){\n  let(width,limit)=(self.output_width(),self.pixel_limit());\n  while self.pixels<limit&&'),
 ('while self.pixels<self.output_pixels()&&self.pixels-from<room{','while self.pixels<limit&&self.pixels-from<room{'),
 ('let count=(width-self.pixels%width).min(room-(self.pixels-from));','let count=(width-self.pixels%width).min(room-(self.pixels-from)).min(limit-self.pixels);'),
])
