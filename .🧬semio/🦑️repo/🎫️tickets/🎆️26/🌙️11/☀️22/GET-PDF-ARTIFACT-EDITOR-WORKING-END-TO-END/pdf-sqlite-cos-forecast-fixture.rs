use std::{cell::Cell, marker::PhantomData};
thread_local! { static FLATTENS: Cell<usize> = const { Cell::new(0) }; }
type PdfStreamBytes = StreamBytes;
struct StreamBytes(Vec<u8>);
impl StreamBytes {
    fn len(&self) -> usize { self.0.len() }
    fn is_empty(&self) -> bool { self.0.is_empty() }
    fn contiguous_at(&self, offset: usize) -> Option<&[u8]> { self.0.get(offset..self.0.len().min(offset+4096)).filter(|slice| !slice.is_empty()) }
    fn to_vec_owner(&self) -> Vec<u8> { FLATTENS.with(|count| count.set(count.get()+1)); self.0.clone() }
}
#[derive(Clone,Copy)]
enum C<'a> { Null, Integer(i64), Real(f64), Float32(f32), Text(&'a str), PagedText(&'a Text), Blob(&'a [u8]) }
struct Text(&'static str);
impl Text { fn text_bytes(&self) -> usize { self.0.len() } }
enum ValueRefusalKind { OwnershipLimit, InvalidValue, WorkLimit }
struct ValueError(&'static str);
impl ValueError { fn new(_: ValueRefusalKind, message: &'static str)->Self{Self(message)} }
enum FloatColumn { Binary64(usize), Binary32(usize) }
fn columns(_: &str) -> &'static [FloatColumn] { &[] }
enum Phase { EncodeNative }
struct Control<'p> { maximum: usize, phantom: PhantomData<&'p ()> }
impl Control<'_> {
    fn check_value_bytes(&self, bytes: usize)->Result<(),ValueError> { if bytes<=self.maximum {Ok(())}else{Err(ValueError("exceeded"))} }
    fn check_rows(&self, _: usize)->Result<(),ValueError>{Ok(())}
    fn checkpoint(&self, _:Phase,_:usize,_:usize)->Result<(),ValueError>{Ok(())}
}
struct Written { bytes: usize, checksum: u64 }
enum Rows<'c,'p> { Owned(Written), Forecast { control:&'c mut Control<'p>, count:usize, bytes:usize } }
struct Projection<'c,'p> { rows:Rows<'c,'p> }
fn insert_ieee754(out:&mut Written,table:&str,cells:&[C<'_>],_:&[FloatColumn])->Result<i64,ValueError>{
    if table=="pdf_cos_value" {
        assert!(matches!(cells[0],C::Text("stream")));
        assert!(matches!(cells[11],C::Integer(1)));
        let C::Blob(bytes)=cells[10] else { panic!("missing stream data"); };
        out.bytes=bytes.len();
        out.checksum=bytes.iter().map(|value| u64::from(*value)).sum();
    }
    Ok(1)
}
mod methods {
    use super::*;
    impl Projection<'_,'_> { __INSERT_METHODS__ }
    __FORECAST__
}
struct Real { negative:bool, coefficient:String, scale:u16 }
struct Reference { num:u32, gen:u16 }
enum PdfObject {
    Null, Bool(bool), Int(i64), Real(Real), Text(String), Date(()), Str(Vec<u8>), Name(String),
    Array(()), Dict(()), Ref(Reference), Stream{data:StreamBytes,filters:()},
}
mod metadata { use super::*; pub fn write_date(_:&mut Projection<'_,'_>,_:&())->Result<i64,ValueError>{Ok(1)} }
fn write_filters(out:&mut Projection<'_,'_>,_:&())->Result<i64,ValueError>{out.insert("pdf_filter_chain",&[])}
__WRITE_SHALLOW__
fn main(){
    for values in std::env::args().skip(1).collect::<Vec<_>>().chunks_exact(3){
        let size:usize=values[0].parse().unwrap();
        let limit:usize=values[1].parse().unwrap();
        let is_forecast=values[2]=="forecast";
        let mut control=Control{maximum:limit,phantom:PhantomData};
        FLATTENS.with(|count|count.set(0));
        let rows=if is_forecast{Rows::Forecast{control:&mut control,count:0,bytes:0}}else{ Rows::Owned(Written{bytes:0,checksum:0}) };
        let mut projection=Projection{rows};
        let data=StreamBytes((0..size).map(|offset| (offset*31+17) as u8).collect());
        let result=write_shallow(&mut projection,&PdfObject::Stream{data,filters:()});
        let (bytes,detail)=match projection.rows{Rows::Forecast{bytes,count,..}=>(bytes,count as u64),Rows::Owned(written)=>(written.bytes,written.checksum)};
        println!("{} {} {} {}",result.is_ok(),bytes,detail,FLATTENS.with(Cell::get));
    }
}
