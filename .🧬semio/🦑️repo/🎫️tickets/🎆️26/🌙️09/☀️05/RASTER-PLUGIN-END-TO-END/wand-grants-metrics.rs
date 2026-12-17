#[derive(Default)]
pub struct Metrics { pub armed: bool, calls: [u64;14], micros: [u64;14], missing_clock:u64, outcome:Option<&'static str>, operation:u64, scans:u64, copy_limited:u64, copy_min:usize, copy_max:usize, work_min:usize, work_max:usize }
pub struct Start { stage:usize, time:Option<u64> }
impl Metrics {
 pub fn start(&mut self,stage:usize,is_wand:bool,clock:fn()->Option<u64>,operation:u64)->Option<Start>{
  if !self.armed {if !is_wand||!semio_framework_job::runtime_diagnostics_enabled(){return None}self.armed=true;self.operation=operation;}
  Some(Start{stage:stage.min(13),time:clock()})
 }
 pub fn scan(&mut self,copy:usize,work:usize){
  if self.scans==0{self.copy_min=copy;self.work_min=work}else{self.copy_min=self.copy_min.min(copy);self.work_min=self.work_min.min(work)}
  self.scans=self.scans.saturating_add(1);self.copy_max=self.copy_max.max(copy);self.work_max=self.work_max.max(work);
  if copy/32<work.min(1024){self.copy_limited=self.copy_limited.saturating_add(1)}
 }
 pub fn finish(&mut self,start:Option<Start>,clock:fn()->Option<u64>,outcome:Option<&'static str>,terminal:bool){
  let Some(start)=start else{return};let end=clock();self.calls[start.stage]=self.calls[start.stage].saturating_add(1);
  match(start.time,end){(Some(begin),Some(end)) if end>=begin=>self.micros[start.stage]=self.micros[start.stage].saturating_add(end-begin),_=>self.missing_clock=self.missing_clock.saturating_add(1)}
  if let Some(outcome)=outcome{self.outcome=Some(outcome)}
  if terminal{
   eprintln!("WAND_STAGE_V2 outcome={} calls={:?} micros={:?} missing_clock={}",self.outcome.unwrap_or("closed-before-outcome"),self.calls,self.micros,self.missing_clock);
   eprintln!("WAND_SPAN_GRANTS_V1 operation={} scans={} copy_limited={} copy_min={} copy_max={} work_min={} work_max={}",self.operation,self.scans,self.copy_limited,self.copy_min,self.copy_max,self.work_min,self.work_max);
   self.armed=false;
  }
 }
}
