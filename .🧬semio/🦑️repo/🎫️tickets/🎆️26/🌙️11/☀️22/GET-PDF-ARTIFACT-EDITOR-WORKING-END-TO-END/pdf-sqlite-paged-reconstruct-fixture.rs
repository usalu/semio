use std::{cell::Cell, marker::PhantomData};
thread_local! { static MAX_COPY: Cell<usize> = const { Cell::new(0) }; }
#[derive(Debug)]
enum ValueRefusalKind { InvalidValue, InvariantViolated, OwnershipLimit, Canceled }
#[derive(Debug)]
struct ValueError(ValueRefusalKind);
impl ValueError { fn literal(kind:ValueRefusalKind,_:&str)->Self{Self(kind)} }
struct NativeDecodeControl<'a>{limit:usize,charged:usize,offset:usize,cancel_at:usize,stages:Vec<usize>, marker:PhantomData<&'a ()>}
impl NativeDecodeControl<'_> {
    fn scoped_stage<T>(&mut self,f:impl FnOnce(&mut Self)->Result<T,ValueError>)->Result<T,ValueError>{f(self)}
    fn begin_stage(&mut self,total:usize)->Result<(),ValueError>{self.stages.push(total);self.offset=0;self.checkpoint()}
    fn checkpoint(&self)->Result<(),ValueError>{if self.offset>=self.cancel_at { Err(ValueError(ValueRefusalKind::Canceled)) }else{Ok(())}}
    fn charge(&mut self,bytes:usize)->Result<(),ValueError>{if self.charged+bytes>self.limit{return Err(ValueError(ValueRefusalKind::OwnershipLimit))} self.charged+=bytes;Ok(())}
    fn advance(&mut self,bytes:usize)->Result<(),ValueError>{self.offset+=bytes;self.checkpoint()}
}
#[derive(Default)]
struct PagedBytes<const N:usize>{pages:Vec<Vec<u8>>}
impl<const N:usize> PagedBytes<N>{
    fn len(&self)->usize{self.pages.iter().map(Vec::len).sum()}
    fn cold_free_slots(&self)->usize{self.pages.last().map_or(0,|page|4096-page.len())}
    fn cold_reservation_bytes(&self)->Result<usize,ValueError>{Ok(4096+16)}
    fn cold_reserve_page(&mut self,bytes:usize)->Result<(usize,usize),ValueError>{assert_eq!(bytes,4112);self.pages.push(Vec::with_capacity(4096));Ok((bytes,0))}
    fn cold_push_slice(&mut self,bytes:&[u8])->usize{
        let copied=self.cold_free_slots().min(bytes.len());
        self.pages.last_mut().unwrap().extend_from_slice(&bytes[..copied]);
        MAX_COPY.with(|max|max.set(max.get().max(copied)));
        copied
    }
    __METHOD__
}
fn main(){
    for values in std::env::args().skip(1).collect::<Vec<_>>().chunks_exact(3){
        let size:usize=values[0].parse().unwrap();
        let limit:usize=values[1].parse().unwrap();
        let cancel_at:usize=values[2].parse().unwrap();
        let source=(0..size).map(|offset|(offset*31+17)as u8).collect::<Vec<_>>();
        let mut control=NativeDecodeControl{limit,charged:0,offset:0,cancel_at,stages:vec![],marker:PhantomData};
        MAX_COPY.with(|max|max.set(0));
        let result=PagedBytes::<786469>::try_from_slice_controlled(&source,&mut control);
        let status=match result{
            Ok(output)=>{assert_eq!(source.iter().copied().collect::<Vec<_>>(),output.pages.into_iter().flatten().collect::<Vec<_>>());"success"},
            Err(ValueError(kind))=>match kind{ValueRefusalKind::InvalidValue=>"extent",ValueRefusalKind::InvariantViolated=>"invariant",ValueRefusalKind::OwnershipLimit=>"limit",ValueRefusalKind::Canceled=>"cancel"},
        };
        println!("{} {} {} {} {}",status,control.charged,control.offset,MAX_COPY.with(Cell::get),control.stages.len());
    }
}
