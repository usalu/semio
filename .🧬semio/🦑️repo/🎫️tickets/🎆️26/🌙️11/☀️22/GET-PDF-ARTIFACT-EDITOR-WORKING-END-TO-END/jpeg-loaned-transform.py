import re
def transform(source):
 def change(old,new):
  nonlocal source
  assert source.count(old)==1,(old,source.count(old))
  source=source.replace(old,new)
 change("pub struct JpegDecodeInput<'a> {pub data:&'a dyn ByteReadSource,",'pub struct JpegDecodeInput {')
 change("pub struct JpegDecodeJob<'a> {",'pub struct JpegDecodeJob {')
 change("pub input:JpegDecodeInput<'a>,",'pub input:JpegDecodeInput,source_identity:usize,source_length:usize,revision:[u8;32],')
 change("impl<'a> JpegDecodeJob<'a> {",'impl JpegDecodeJob {')
 change("pub fn new(input:JpegDecodeInput<'a>)->Result<Self,(JpegDecodeError,JpegDecodeInput<'a>)>{", "pub fn new(input:JpegDecodeInput,source:&dyn ByteReadSource,revision:[u8;32],effect:&mut RetainedAllocationEffect<'_>)->Result<Self,(JpegDecodeError,JpegDecodeInput)>{let grant=effect.grant();let quote=2u64.saturating_mul(1+input.source_depth as u64);if grant.maximum_items<1||grant.maximum_depth<input.source_depth.max(1)||grant.maximum_copy_bytes<size_of::<Self>()||effect.remaining_work_units().unwrap_or(0)<quote{return Err((JpegDecodeError::WorkLimit,input))}if !matches!(effect.performed(quote),Ok(true)){return Err((JpegDecodeError::WorkLimit,input))}")
 source=source.replace('input.data.byte_len()','source.byte_len()').replace('input.data.byte_at(', 'source.byte_at(')
 source=source.replace('self.source.byte_len()', 'self.source_length').replace('self.source.byte_at(', 'source.byte_at(')
 change('Ok(Self{input,source_reads:', 'Ok(Self{source_identity:source as *const dyn ByteReadSource as *const () as usize,source_length:source.byte_len(),revision,input,source_reads:')
 change('pub fn source(&self)->&dyn ByteReadSource{self.input.data}', 'pub fn source_matches(&self,source:&dyn ByteReadSource,revision:[u8;32])->bool{self.source_identity==source as *const dyn ByteReadSource as *const () as usize&&self.source_length==source.byte_len()&&self.revision==revision}')
 change("pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)", "pub fn advance(&mut self,source:&dyn ByteReadSource,revision:[u8;32],effect:&mut RetainedAllocationEffect<'_>)")
 change('self.last_items=0;self.last_copy=0;self.last_capacity=0;self.check()?;', 'if !self.source_matches(source,revision){return Err(invalid("JPEG source identity changed"))}self.last_items=0;self.last_copy=0;self.last_capacity=0;self.check()?;')
 for name in ['read_source','byte','u16','step','marker_step','open_metadata','frame','table_step','start_scan','read_bit','read_bits','receive','symbol','refine','decode_block','entropy_step']:
  pattern=r'(fn '+name+r'\(&(?:mut )?self)'
  source,count=re.subn(pattern,r'\1,source:&dyn ByteReadSource',source)
  assert count==1,(name,count)
  source=source.replace('self.'+name+'(', 'self.'+name+'(source,')
 return source

def qualify(source):
 source=source.replace('[u8;32]','OriginalSourceTurnIdentity')
 source=source.replace('source_identity:usize,','')
 source=source.replace('source_identity:source as *const dyn ByteReadSource as *const () as usize,','')
 source=source.replace('self.source_identity==source as *const dyn ByteReadSource as *const () as usize&&','')
 return source
