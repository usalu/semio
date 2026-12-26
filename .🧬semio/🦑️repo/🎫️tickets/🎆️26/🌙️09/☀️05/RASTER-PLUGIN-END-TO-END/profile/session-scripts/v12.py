import sys,shutil,pathlib,re
L,S=map(pathlib.Path,sys.argv[1:3])
def edit(rel,pairs,append=''):
    for side in 'ab':
        p=S/side/rel;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy(L/rel,p)
    p=S/'b'/rel;t=p.read_text()
    for old,new,*n in pairs:
        n=n[0] if n else 1
        assert t.count(old)==n,(rel,old[:90],t.count(old));t=t.replace(old,new)
    p.write_text(t+append)
D='🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/'
batch=next((L/D).glob('*batch*/*.rs')).relative_to(L)
src=(L/batch).read_text()
i=src.index(' fn transform_batch');j=src.index('\n}',src.index(' fn pixel_batch'))
new=''' fn transform_batch(&mut self,left:Left,batch:&mut Batch){
  while self.transform_component<self.component_count&&self.components[self.transform_component].bands[0]!=-1{
   let(count,work)=self.transform_run();
   if batch.affords(left,1,64,work)==0{return}
   self.transform_span(count);batch.add(1,64,work);
  }
 }
 fn pixel_batch(&mut self,left:Left,batch:&mut Batch){
  while self.pixels<self.output_pixels(){
   let count=self.pixel_run();
   if batch.affords(left,1,4,count as u64)==0{return}
   self.pixel_run_into_image(count);batch.add(1,4,count as u64);
  }
 }'''
edit(str(batch),[(src[i:j],new)])
edit(D+'📐️idct/🦀️.rs',[('impl JpegDecodeJob{\n','''/// 📏️ The most work units one transform or conversion action performs: one inverse pass over a block,
/// a few microseconds, so the actions a turn grants move thousands of blocks.
pub(super) const RUN_WORK:usize=512;

impl JpegDecodeJob{
 /// 🧮️ The elements and work units of the next transform action of the current block.
 pub(super) fn transform_run(&self)->(usize,u64){
  let(total,cost)=if self.transform_stage==0{(64,1)}else{(self.points*self.points,self.points)};
  let count=(RUN_WORK/cost).min(total-self.transform_at);
  (count,(count*cost)as u64)
 }
 /// 📏️ The pixels of the next conversion action: the rest of the current row, at most [`RUN_WORK`].
 pub(super) fn pixel_run(&self)->usize{
  let width=self.output_width();
  RUN_WORK.min(width-self.pixels%width).min(self.output_pixels()-self.pixels)
 }
 /// 🖌️ Converts the next `count` pixels into the dense image.
 pub(super) fn pixel_run_into_image(&mut self,count:usize){
  let at=self.pixels*4;let mut output=std::mem::take(&mut self.image.pixels);
  self.convert_span(self.pixels,&mut output[at..at+count*4]);
  self.image.pixels=output;self.pixels+=count;
 }
''')])
edit(D+'🦀️.rs',[
 ('let work=if self.transform_stage==0{1}else{self.points as u64};self.transform_span(1);Ok(work)','let(count,work)=self.transform_run();self.transform_span(count);Ok(work)'),
 ('let mut rgba=[0;4];self.convert_span(self.pixels,&mut rgba);if let Some(output)=self.paged_output.as_mut(){output.samples.push_reserved(rgba).map_err(|_|invalid("JPEG paged output backing disappeared"))?;}else{let at=self.pixels*4;self.image.pixels[at..at+4].copy_from_slice(&rgba);}self.pixels+=1;Ok(())',
  'if self.paged_output.is_none(){let count=self.pixel_run();self.pixel_run_into_image(count);return Ok(())}let mut rgba=[0;4];self.convert_span(self.pixels,&mut rgba);if let Some(output)=self.paged_output.as_mut(){output.samples.push_reserved(rgba).map_err(|_|invalid("JPEG paged output backing disappeared"))?;}self.pixels+=1;Ok(())'),
 ('"transform"=>if self.transform_component==self.component_count||self.transform_stage==0{1}else{self.points as u64},','"transform"=>if self.transform_component==self.component_count{1}else{self.transform_run().1},'),
 ('"pixels" if self.pixels<self.output_pixels()=>self.paged_output.as_ref().map_or(1,','"pixels" if self.pixels<self.output_pixels()=>self.paged_output.as_ref().map_or_else(||self.pixel_run()as u64,'),
])
law='''
/// ⚖️ Decoding 1, 6 and 12 megapixels takes turns in proportion to the pixels, and 12 megapixels stay
/// within the turns of a 15 s import. The input is a flat grayscale baseline stream built here.
#[test] fn jpeg_turns_grow_linearly_with_the_pixels(){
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
    let turns=|width:u16,height:u16|{
        let data=flat(width,height);let mut decoder=JpegDecodeJob::new(JpegDecodeInput{data,max_pixels:1<<26,max_bytes:1<<26,max_segments:64,max_working_bytes:1<<29}).unwrap();
        for turn in 1..1_000_000u32{
            let funded=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<24,maximum_capacity_bytes:decoder.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:1};
            let(result,_)=effect::with_effect(funded,1<<20,&mut None,|effect|decoder.advance(effect));
            if result.unwrap().0.done{return turn}
        }
        panic!("decode did not finish")
    };
    let sizes=[(1000u16,1000u16),(3000,2000),(4000,3000)];
    let measured:Vec<f64>=sizes.iter().map(|&(w,h)|f64::from(turns(w,h))).collect();
    let per_megapixel:Vec<f64>=sizes.iter().zip(&measured).map(|(&(w,h),turns)|turns/(f64::from(w)*f64::from(h)/1e6)).collect();
    let(low,high)=per_megapixel.iter().fold((f64::MAX,0f64),|(low,high),&rate|(low.min(rate),high.max(rate)));
    assert!(high<low*1.25,"turns per megapixel grow with the image: {per_megapixel:?}");
    assert!(measured[2]<=1000.,"12 megapixels take {} turns",measured[2]);
}
'''
edit(D+'🧪️tests/🦀️.rs',[
 ('assert!(decoder.next_work_unit_demand()<=64,"JPEG action exceeds interactive work");','assert!(decoder.next_work_unit_demand()<=512,"JPEG action exceeds interactive work");'),
 ('effect::with_effect(funded,64,&mut None,|e|decoder.advance(e)).unwrap();assert!(receipt.fits(funded));assert_ne!(next,before,','effect::with_effect(funded,512,&mut None,|e|decoder.advance(e)).unwrap();assert!(receipt.fits(funded));assert_ne!(next,before,'),
 ('fn paged_progressive_jpeg_decodes_one_byte_pages_under_64_work(){','fn paged_progressive_jpeg_decodes_one_byte_pages_under_512_work(){'),
 ('assert!(decoder.next_work_unit_demand()<=64);','assert!(decoder.next_work_unit_demand()<=512);',2),
 ('let(after,receipt)=effect::with_effect(funded,64,','let(after,receipt)=effect::with_effect(funded,512,'),
],law)
R='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/📂️file/🦀️.rs'
t=(L/R).read_text()
old='ToolExecutionContract::resumable(RAW_BYTES, 4096, 4096, OUTPUT_BYTES, 7500, 64, 1)'
anchor=next(l for l in t.split('\n') if l.startswith('const IMPORTING'))
edit(R,[(old,old.replace('4096, 4096,','4096, IMPORT_WORK_UNITS,'),2),(anchor,'/// ⛽️ The work one import step may perform: a turn\'s item and byte grants bound its time, this only\n/// keeps one step from being cut to a few hundred samples.\nconst IMPORT_WORK_UNITS: u64 = 1 << 20;\n'+anchor)])
