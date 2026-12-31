//! 🗜️ Bounded PackBits row cursor over original PSD channel spans.
use semio_s_artifact_stdio_psd::{PsdError,PsdSourceSpan};
use semio_s_artifact_stdio_psd_compression::{unpack_bits_chunk_observed,PackBitsCursor};

/// 🪜️ One channel's source-relative PackBits rows.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct RlePlane { span:PsdSourceSpan,width:usize,height:usize,count_width:usize,table:usize,packed:usize,packed_end:usize,row:usize,produced:usize,active:bool,cursor:PackBitsCursor }
impl RlePlane {
    pub(super) fn new(span:PsdSourceSpan,width:usize,height:usize,count_width:usize)->Result<Self,PsdError> {
        if width==0 || height==0 { return Err(PsdError::Malformed("empty PackBits channel")) }
        let table=span.start.checked_add(2).ok_or(PsdError::Malformed("PackBits table"))?;
        let packed=height.checked_mul(count_width).and_then(|n|table.checked_add(n)).filter(|n|*n<=span.end).ok_or(PsdError::Truncated("PackBits row table"))?;
        Ok(Self { span,width,height,count_width,table,packed,packed_end:packed,row:0,produced:0,active:false,cursor:PackBitsCursor::default() })
    }
    pub(super) fn active(&self)->bool { self.active }
    pub(super) fn needs_drain(&self)->bool { self.active && self.produced==self.width }
    pub(super) fn start_row(&mut self,source:&[u8])->Result<(),PsdError> {
        if self.active || self.row>=self.height { return Err(PsdError::Malformed("PackBits row cursor")) }
        let at=self.table+self.row*self.count_width;let count=source[at..at+self.count_width].iter().fold(0_usize,|n,byte|(n<<8)|usize::from(*byte));
        self.packed_end=self.packed.checked_add(count).filter(|end|*end<=self.span.end).ok_or(PsdError::Truncated("PackBits row"))?;
        self.produced=0;self.cursor=PackBitsCursor::default();self.active=true;Ok(())
    }
    pub(super) fn step(&mut self,source:&[u8],scratch:&mut Vec<u8>)->Result<Option<u8>,PsdError> {
        if !self.active { return Err(PsdError::Malformed("PackBits row cursor")) }
        scratch.clear();let mut observed=0;let (_,done)=unpack_bits_chunk_observed(&source[self.packed..self.packed_end],self.width-self.produced,scratch,&mut self.cursor,1,&mut observed)?;
        if scratch.len()>1 || (observed==0 && !done) { return Err(PsdError::Malformed("PackBits progress")) }
        let byte=scratch.first().copied();self.produced+=scratch.len();
        if done { if self.produced!=self.width { return Err(PsdError::Malformed("PackBits row extent")) }self.packed=self.packed_end;self.row+=1;self.active=false;if self.row==self.height && self.packed!=self.span.end { return Err(PsdError::Malformed("PackBits channel extent")) } }
        Ok(byte)
    }
}
