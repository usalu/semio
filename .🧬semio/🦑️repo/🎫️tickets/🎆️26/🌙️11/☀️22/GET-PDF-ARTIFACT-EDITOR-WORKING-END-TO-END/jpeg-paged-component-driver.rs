fn close_pages<T:Copy>(pages:&mut ComponentPages<T>){
 loop{
  let demand=pages.pages.last().map(|page|page.capacity()*std::mem::size_of::<T>()).unwrap_or(pages.table_bytes);
  if demand==0{assert_eq!(pages.close_one(0),Some(0));break}
  let before=(pages.pages.len(),pages.length,pages.capacity,pages.table_bytes);
  assert_eq!(pages.close_one(demand-1),None);assert_eq!((pages.pages.len(),pages.length,pages.capacity,pages.table_bytes),before);
  assert_eq!(pages.close_one(demand),Some(demand));
 }
}
fn close(job:&mut JpegDecodeJob){for component in &mut job.components {close_pages(&mut component.coefficients);close_pages(&mut component.samples)}}
fn input(data:Vec<u8>)->JpegDecodeInput{JpegDecodeInput{data,max_pixels:2097152,max_bytes:67108864,max_segments:65536,max_working_bytes:536870912}}
fn step(job:&mut JpegDecodeJob,deny:bool)->Result<(JpegDecodeProgress,semio_framework_value::retained_clone::RetainedCloneProgress),JpegDecodeError>{
 let capacity=job.next_capacity_byte_demand();let mut fuel=4096;
 let grant=semio_framework_value::Grant{maximum_items:32,maximum_depth:1,maximum_copy_bytes:8192,maximum_capacity_bytes:if deny{capacity.saturating_sub(1)}else{capacity}};
 let mut effect=RetainedAllocationEffect{allowance:&mut fuel,grant,actual:None};let result=job.advance(&mut effect);if let Ok((_,receipt))=&result{assert!(receipt.copied_bytes<=grant.maximum_copy_bytes&&receipt.retained_capacity_bytes<=grant.maximum_capacity_bytes);assert_eq!(effect.actual.unwrap_or(0),receipt.retained_capacity_bytes)}result
}
fn main(){
 let args:Vec<_>=std::env::args_os().collect();let source=std::fs::read(&args[1]).unwrap();let mut job=JpegDecodeJob::new(input(source.clone())).unwrap();let mut turns=0;
 loop{let before=job.progress();let capacity=job.next_capacity_byte_demand();
  if capacity>BACKING_CEILING {assert_eq!(args.get(3).and_then(|v|v.to_str()),Some("components"));assert_eq!(job.allocate_at,job.component_count*2);job.cancel();close(&mut job);drop(job);let allocated=ALLOCATED.load(Ordering::Relaxed);assert_eq!(allocated,RELEASED.load(Ordering::Relaxed));assert!(LARGEST.load(Ordering::Relaxed)<=BACKING_CEILING);println!("RGBA requires {capacity} contiguous bytes; {allocated} component bytes closed, largest {}",LARGEST.load(Ordering::Relaxed));return}
  assert!(job.next_work_unit_demand()<=4096);
  if capacity>0{let allocated=ALLOCATED.load(Ordering::Relaxed);assert_eq!(step(&mut job,true).unwrap(),(before,Default::default()));assert_eq!(allocated,ALLOCATED.load(Ordering::Relaxed))}
  let (progress,receipt)=step(&mut job,false).unwrap();assert!(receipt.copied_items>0&&progress.work-before.work<=4096);turns+=1;assert!(turns<1_000_000);if progress.done{break}
 }
 let image=job.result().unwrap();std::fs::write(&args[2],&image.pixels).unwrap();job.cancel();close(&mut job);drop(job);
 let mut cancelled=JpegDecodeJob::new(input(source)).unwrap();let start=ALLOCATED.load(Ordering::Relaxed);
 loop{let (progress,receipt)=step(&mut cancelled,false).unwrap();assert!(receipt.copied_items>0);if ALLOCATED.load(Ordering::Relaxed)-start>=8192||progress.done{break}}
 cancelled.cancel();assert!(matches!(step(&mut cancelled,false),Err(JpegDecodeError::Cancelled)));close(&mut cancelled);drop(cancelled);
 let allocated=ALLOCATED.load(Ordering::Relaxed);let released=RELEASED.load(Ordering::Relaxed);assert_eq!(allocated,released);assert!(LARGEST.load(Ordering::Relaxed)<=BACKING_CEILING);
 println!("{turns} turns, component backing allocated and released {allocated}, largest {}",LARGEST.load(Ordering::Relaxed));
}
