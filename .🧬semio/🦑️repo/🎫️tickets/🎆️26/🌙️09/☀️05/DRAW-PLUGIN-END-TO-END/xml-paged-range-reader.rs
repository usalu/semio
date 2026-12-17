/// 📏️ One paid replay step over an original XML byte range.
#[derive(Debug)]
pub enum XmlPagedRangeTurn{Denied,Skipped,Scalar(char),Complete}
/// 🔁️ Replays ascending ranges without searching or flattening original source pages.
pub struct XmlPagedRangeScan{scan:SvgPagedSourceScan}
impl XmlPagedRangeScan{
    /// 🌱️ Starts an independent replay at the beginning of the original source.
    pub fn new(source:&SvgPagedSourceCopy)->Result<Self,semio_framework_value::ValueError>{Ok(Self{scan:SvgPagedSourceScan::new(source)?})}
    /// ⏱️ Skips or borrows one scalar towards the selected ascending byte range.
    pub fn advance(&mut self,source:&SvgPagedSourceCopy,start:usize,end:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(XmlPagedRangeTurn,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{
        use semio_framework_value::ValueError;if !source.is_complete()||source.identity!=self.scan.identity||source.length!=self.scan.length||source.pages.len()!=self.scan.pages{return Err(ValueError::invariant("XML replay source changed"));}if start>end||end>self.scan.length||self.scan.position>end{return Err(ValueError::invariant("XML source range is invalid or out of order"));}if self.scan.position==end{return Ok((XmlPagedRangeTurn::Complete,Default::default()));}let before=self.scan.position;let(c,receipt)=self.scan.advance_scalar(source,effect)?;let Some(c)=c else{return Ok((XmlPagedRangeTurn::Denied,receipt));};if self.scan.position>end||before<start&&self.scan.position>start{return Err(ValueError::invariant("XML source range splits a scalar").with_retained_progress(receipt));}Ok((if before<start{XmlPagedRangeTurn::Skipped}else{XmlPagedRangeTurn::Scalar(c)},receipt))
    }
}
