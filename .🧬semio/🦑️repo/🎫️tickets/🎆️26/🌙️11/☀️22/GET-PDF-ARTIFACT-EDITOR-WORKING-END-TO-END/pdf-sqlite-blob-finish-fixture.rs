#[derive(Debug)]
enum ValueRefusalKind { InvariantViolated, Canceled }
struct ValueError(ValueRefusalKind);
impl ValueError { fn literal(kind:ValueRefusalKind,_:&str)->Self{Self(kind)} }
trait ByteReadSource {
    fn byte_len(&self)->usize;
    fn contiguous_fragment(&self,offset:usize)->Option<&[u8]>;
    fn read_bytes(&self,offset:usize,buffer:&mut [u8])->usize;
}
struct Source { bytes:Vec<u8>, fragment:usize, broken_at:usize, overread:bool }
impl ByteReadSource for Source {
    fn byte_len(&self)->usize{self.bytes.len()}
    fn contiguous_fragment(&self,offset:usize)->Option<&[u8]>{
        if self.fragment==0||offset>=self.broken_at{return None}
        self.bytes.get(offset..self.bytes.len().min(offset+self.fragment).min(self.broken_at))
    }
    fn read_bytes(&self,offset:usize,buffer:&mut [u8])->usize{
        if offset>=self.broken_at{return if self.overread{buffer.len()+1}else{0}}
        let limit=self.bytes.len().min(offset+buffer.len()).min(self.broken_at);
        buffer[..limit-offset].copy_from_slice(&self.bytes[offset..limit]);
        limit-offset
    }
}
mod mounted {
    use super::*;
    __METHOD__
}
fn main(){
    for values in std::env::args().skip(1).collect::<Vec<_>>().chunks_exact(7){
        let size:usize=values[0].parse().unwrap();
        let fragment:usize=values[1].parse().unwrap();
        let cap:usize=values[2].parse().unwrap();
        let cancel_at:usize=values[3].parse().unwrap();
        let broken_at:usize=values[4].parse().unwrap();
        let overread=values[5]=="1";
        let occupied=values[6]=="1";
        let source=Source{bytes:(0..size).map(|offset|(offset*31+17)as u8).collect(),fragment,broken_at,overread};
        let mut output=Vec::with_capacity(cap);
        if occupied{output.push(17);}
        let start_ptr=output.as_ptr();
        let mut maximum_progress_step=0;
        let mut last_position=0;
        let mut checkpoints=0;
        let result=mounted::fill_blob(&source,&mut output,&mut |offset,total|{
            assert_eq!(total,size);
            checkpoints+=1;
            maximum_progress_step=maximum_progress_step.max(offset-last_position);
            last_position=offset;
            if offset>=cancel_at{Err(ValueError(ValueRefusalKind::Canceled))}else{Ok(())}
        });
        let status=match result{Ok(())=>"complete",Err(ValueError(ValueRefusalKind::InvariantViolated))=>"invariant",Err(ValueError(ValueRefusalKind::Canceled))=>"cancel"};
        assert_eq!(output.as_ptr(),start_ptr);
        println!("{} {} {} {} {}",status,output.len(),output.iter().map(|value|u64::from(*value)).sum::<u64>(),maximum_progress_step,checkpoints);
    }
}
