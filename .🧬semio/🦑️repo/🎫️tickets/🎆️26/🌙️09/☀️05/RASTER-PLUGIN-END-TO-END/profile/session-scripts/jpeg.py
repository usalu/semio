import sys,pathlib
root=pathlib.Path(sys.argv[1])
def edit(rel,pairs,append=''):
    p=root/rel;t=p.read_text()
    for old,new,*n in pairs:
        n=n[0] if n else 1
        assert t.count(old)==n,(rel,old[:90],t.count(old));t=t.replace(old,new)
    p.write_text(t+append)
D='🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/'
p=root/(D+'🏃️batch/🦀️.rs');t=p.read_text()
i=t.index('impl JpegDecodeJob{')
head=t[:i]
a='''//! 🏃️ Batched hot actions of the JPEG decoder. A batch performs many actions of one kind in one
//! tight loop and charges exactly what the same actions cost one at a time. See [`super`].
'''
assert head.count(a)==1
head=head.replace(a,'''//! 🏃️ The hot actions of the JPEG decoder. One action is a run of at most [`RUN_WORK`] work units,
//! less when the turn's work runs short, so the actions a turn grants move whole images while the
//! time between two cancellation checks stays well under a millisecond. See [`super`].
''')
head=head.replace('use super::*;\n','''use super::*;

/// 📏️ The most work units one action performs.
const RUN_WORK:u64=32_768;
''')
p.write_text(head+'''impl JpegDecodeJob{
 /// ⏩️ Runs the hot phase as far as the grant and `continue_work` allow; an empty batch leaves the next action to the single step.
 pub(super) fn batch(&mut self,left:Left,continue_work:&mut dyn FnMut()->bool)->Batch{
  let mut batch=Batch::default();
  match self.phase{
   "initialize"=>self.initialize_batch(left,&mut batch,continue_work),
   "entropy"=>self.entropy_batch(left,&mut batch,continue_work),
   "transform"=>self.transform_batch(left,&mut batch,continue_work),
   "pixels" if self.paged_output.is_none()=>self.pixel_batch(left,&mut batch,continue_work),
   _=>{}
  }
  batch
 }
 fn initialize_batch(&mut self,left:Left,batch:&mut Batch,continue_work:&mut dyn FnMut()->bool){
  while self.phase=="initialize"&&batch.affords(left,1,256,256)==1&&continue_work(){
   let room=RUN_WORK.min(left.work-batch.work);let mut run=0;
   while self.phase=="initialize"&&run+256<=room{run+=self.initialize_step();}
   batch.add(1,256,run);
  }
 }
 fn entropy_batch(&mut self,left:Left,batch:&mut Batch,continue_work:&mut dyn FnMut()->bool){
  while self.phase=="entropy"&&batch.affords(left,1,256,64)==1&&!self.pending_source_window()&&continue_work(){
   let room=RUN_WORK.min(left.work-batch.work);let mut run=0;
   while run+64<=room&&self.phase=="entropy"&&!self.pending_source_window(){
    self.entropy_turn_work=0;let result=self.entropy_cursor_step();let performed=self.entropy_turn_work.saturating_add(1);
    run+=performed;
    batch.failure=if performed>64{Some(invalid("JPEG action exceeded its original grant"))}else{result.err()};
    if batch.failure.is_some(){break}
   }
   batch.add(1,256,run);
   if batch.failure.is_some(){return}
  }
 }
 fn transform_batch(&mut self,left:Left,batch:&mut Batch,continue_work:&mut dyn FnMut()->bool){
  while self.transform_ready()&&batch.affords(left,1,64,self.points as u64)==1&&continue_work(){
   let room=RUN_WORK.min(left.work-batch.work);let mut run=0;
   while self.transform_ready(){
    let cost=if self.transform_stage==0{1}else{self.points as u64};let count=(room-run)/cost;
    if count==0{break}
    run+=self.transform_span(usize::try_from(count).unwrap_or(usize::MAX))as u64*cost;
   }
   batch.add(1,64,run);
  }
 }
 /// 🧮️ Whether a block still waits for its inverse transform.
 fn transform_ready(&self)->bool{self.transform_component<self.component_count&&self.components[self.transform_component].bands[0]!=-1&&self.transform_stage<=2}
 fn pixel_batch(&mut self,left:Left,batch:&mut Batch,continue_work:&mut dyn FnMut()->bool){
  let width=self.output_width();
  while self.pixels<self.output_pixels()&&batch.affords(left,1,4,1)==1&&continue_work(){
   let room=usize::try_from(RUN_WORK.min(left.work-batch.work)).unwrap_or(usize::MAX);let from=self.pixels;
   let mut output=std::mem::take(&mut self.image.pixels);
   while self.pixels<self.output_pixels()&&self.pixels-from<room{
    let count=(width-self.pixels%width).min(room-(self.pixels-from));
    self.convert_span(self.pixels,&mut output[self.pixels*4..(self.pixels+count)*4]);self.pixels+=count;
   }
   self.image.pixels=output;batch.add(1,4,(self.pixels-from)as u64);
  }
 }
}
''')
edit(D+'🦀️.rs',[
 ('pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<\'_>)->Result<(JpegDecodeProgress,RetainedCloneProgress),JpegDecodeError>{\n',
  'pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<\'_>)->Result<(JpegDecodeProgress,RetainedCloneProgress),JpegDecodeError>{self.advance_while(effect,&mut||true)}\n /// ⏱️ Advances while the grant lasts and `continue_work` holds, asked between actions; a turn always performs one.\n pub fn advance_while(&mut self,effect:&mut RetainedAllocationEffect<\'_>,continue_work:&mut dyn FnMut()->bool)->Result<(JpegDecodeProgress,RetainedCloneProgress),JpegDecodeError>{\n  let mut asked=false;let continue_work=&mut||{let go=!asked||continue_work();asked=true;go};\n'),
 ('   if matches!(self.phase,"complete"|"transferred"){break;}\n','   if matches!(self.phase,"complete"|"transferred")||self.last_items!=0&&!continue_work(){break;}\n'),
 ('let done=self.batch(left);','let done=self.batch(left,continue_work);'),
])
B='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/🦀️.rs'
edit(B,[
 ('  let(jpeg,gif,still)=(&mut self.jpeg,&mut self.gif,still_machine_mut(&mut self.bmp,&mut self.tiff,&mut self.webp));\n  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|match(jpeg,still){\n   (Some(job),_)=>job.advance(effect)',
  '  let cancel=cx.borrowed_original_cancel_token()?;let now=cx.clock_source();let deadline=cx.deadline_us();\n  let(jpeg,gif,still)=(&mut self.jpeg,&mut self.gif,still_machine_mut(&mut self.bmp,&mut self.tiff,&mut self.webp));\n  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|match(jpeg,still){\n   (Some(job),_)=>job.advance_while(effect,&mut||!cancel.is_cancelled_now()&&now().is_some_and(|instant|instant<deadline))'),
])
R='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/📂️file/🦀️.rs'
t=(root/R).read_text()
old='ToolExecutionContract::resumable(RAW_BYTES, 4096, 4096, OUTPUT_BYTES, 7500, 64, 1)'
anchor=next(l for l in t.split('\n') if l.startswith('const IMPORTING'))
edit(R,[(old,old.replace('4096, 4096,','4096, IMPORT_WORK_UNITS,'),2),(anchor,'/// ⛽️ The work one import step may perform: the turn\'s item and byte grants and the step\'s deadline\n/// bound its time, this only keeps one step from being cut to a few hundred samples.\nconst IMPORT_WORK_UNITS: u64 = 1 << 24;\n'+anchor)])
law='''
/// ⚖️ Decoding 1, 6 and 12 megapixels takes a handful of turns under the grant a browser turn lends
/// (4,096 actions, 256 KiB of copy). The input is a flat grayscale baseline stream built here.
#[test] fn jpeg_turns_stay_few_under_the_browser_turn_grant(){
    fn flat(width:u16,height:u16)->Vec<u8>{
        let segment=|out:&mut Vec<u8>,marker:u8,body:&[u8]|{out.extend([255,marker]);out.extend((body.len()as u16+2).to_be_bytes());out.extend(body);};
        let mut out=vec![255,216];
        let mut quant=vec![0];quant.extend([1;64]);segment(&mut out,219,&quant);
        let mut frame=vec![8];frame.extend(height.to_be_bytes());frame.extend(width.to_be_bytes());frame.extend([1,1,17,0]);segment(&mut out,192,&frame);
        for class in [0,16]{let mut table=vec![class,1];table.extend([0;15]);table.push(0);segment(&mut out,196,&table);}
        segment(&mut out,218,&[1,1,0,0,63,0]);
        let bits=(usize::from(width).div_ceil(8))*(usize::from(height).div_ceil(8))*2;
        out.extend(std::iter::repeat_n(0,bits/8));
        if bits%8!=0{out.push(255>>(bits%8));}
        out.extend([255,217]);out
    }
    for(width,height,most)in [(1000u16,1000u16,4u32),(3000,2000,12),(4000,3000,24)]{
        let mut decoder=job(JpegDecodeInput{data:flat(width,height),max_pixels:1<<26,max_bytes:1<<26,max_segments:64,max_working_bytes:1<<29});
        let mut turns=0;
        loop{
            turns+=1;assert!(turns<=most,"{width}x{height} takes more than {most} turns");
            let funded=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<18,maximum_capacity_bytes:decoder.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:1};
            let result=effect::with_effect(funded,1<<30,&mut None,|effect|decoder.advance(effect));
            if result.unwrap().0.done{break}
        }
        drain(decoder);
    }
}

/// ⏱️ A turn whose time is over performs one action and yields; the next turn continues.
#[test] fn jpeg_turn_stops_when_its_time_is_over(){
    let fixture=fixture();let mut decoder=job(request(&fixture["cases"][0]));
    for _ in 0..1000000{
        let funded=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<29,maximum_release_bytes:0,maximum_depth:1};
        let result=effect::with_effect(funded,1<<20,&mut None,|effect|decoder.advance_while(effect,&mut||false));
        assert!(decoder.last_turn_progress().copied_items<=1);
        if result.unwrap().0.done{break}
    }
    assert!(decoder.progress().done);drain(decoder);
}
'''
edit(D+'🧪️tests/🦀️.rs',[],law)
