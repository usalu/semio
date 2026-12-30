struct Pages<'a>(&'a [u8]);
impl ByteReadSource for Pages<'_> {
 fn byte_len(&self)->usize{self.0.len()}
 fn byte_at(&self,index:usize)->Option<u8>{self.contiguous_fragment(index)?.first().copied()}
 fn contiguous_fragment(&self,offset:usize)->Option<&[u8]>{if offset>=self.0.len(){return None}let end=((offset/4096+1)*4096).min(self.0.len());Some(&self.0[offset..end])}
}
fn run(source:&dyn ByteReadSource)->(Vec<u8>,u64,usize){
 let input=JpegDecodeInput{data:source,max_pixels:1_000_000,max_bytes:8*1024*1024,max_segments:256,max_working_bytes:64*1024*1024};
 let mut job=JpegDecodeJob::new(input).unwrap_or_else(|_|panic!("input"));let mut calls=0;
 while !job.progress().done {let quota=job.next_work_unit_demand();assert!(quota<=4096);let capacity=job.next_capacity_byte_demand();let mut room=quota.saturating_sub(1);let mut denied=RetainedAllocationEffect{allowance:&mut room,grant:semio_framework_value::Grant{maximum_items:1,maximum_depth:1,maximum_copy_bytes:8192,maximum_capacity_bytes:capacity},actual:None};let before=job.progress();let (same,receipt)=job.advance(&mut denied).unwrap();assert_eq!(before,same);assert_eq!(receipt.copied_items,0);
 let mut room=quota;let mut effect=RetainedAllocationEffect{allowance:&mut room,grant:semio_framework_value::Grant{maximum_items:1,maximum_depth:1,maximum_copy_bytes:8192,maximum_capacity_bytes:capacity},actual:None};let (_,receipt)=job.advance(&mut effect).unwrap();assert_eq!(receipt.copied_items,1);calls+=1;assert!(calls<1_000_000)}
 (job.result().unwrap().pixels.clone(),job.progress().work,calls)
}
fn main(){let args:Vec<_>=std::env::args_os().collect();let data=std::fs::read(&args[1]).unwrap();let paged=Pages(&data);let (a,wa,ca)=run(&data);let (b,wb,cb)=run(&paged);assert_eq!(a,b);assert_eq!((wa,ca),(wb,cb));std::fs::write(&args[2],b).unwrap();println!("bytes={} work={} turns={}",data.len(),wb,cb);}
