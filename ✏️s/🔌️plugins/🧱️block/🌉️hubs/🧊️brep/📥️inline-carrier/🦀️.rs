//! 📥️ Bounded borrowed SBRP carrier. Its source ID is a producer claim, not authenticated origin.
use super::{Frame, Unit, INLINE_SOURCE_MAX_DECODED_BYTES};
use super::carrier::{BrepSourceCarrier, MAX_SOURCE_ID_BYTES, MAX_SOURCE_ID_CHARACTERS, SOURCE_CARRIER_HEADER_BYTES, parse_header};
semio_framework_value::artifact_retire_leaf!(Unit);
semio_framework_value::artifact_retire_leaf!(Frame);

/// 📏️ Largest carrier accepted by the inline representation receiver.
pub const INLINE_CARRIER_MAX_BYTES: usize = SOURCE_CARRIER_HEADER_BYTES + MAX_SOURCE_ID_BYTES + INLINE_SOURCE_MAX_DECODED_BYTES;

/// 🚫️ The carrier is outside the complete bounded inline profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidInlineCarrier;

/// ✅️ Checks the inline carrier without parsing its Pack or authenticating the producer claim.
pub fn parse_inline_carrier(bytes: &[u8]) -> Result<BrepSourceCarrier<'_>, InvalidInlineCarrier> {
    parse_header(bytes, bytes.len(), INLINE_SOURCE_MAX_DECODED_BYTES)
        .and_then(|header| header.borrow(bytes))
        .map_err(|_| InvalidInlineCarrier)
}

/// 🪪️ A bounded producer claim retained separately from the picker loan and output identity.
#[derive(semio_framework_value::RetireOwned)]
pub struct CapturedClaim { bytes:[u8;MAX_SOURCE_ID_BYTES], len:usize, pub unit:Unit, pub frame:Frame, pub pack_offset:usize, pub pack_len:usize }
impl CapturedClaim {
    /// \u{1f3f7}\uFE0F The unchanged UTF-8 producer claim; this is not authenticated origin.
    pub fn source_id(&self)->&str{std::str::from_utf8(&self.bytes[..self.len]).expect("validated UTF-8 claim")}
}

/// 🧵️ Copies one claimed-ID scalar per funded turn while its source owner stays stable.
#[derive(semio_framework_value::RetireOwned)]
pub struct ClaimCapture { source:usize, extent:usize, revision:u64, claim:Option<CapturedClaim>, at:usize, characters:usize, non_whitespace:bool, cancelled:bool }
impl ClaimCapture {
    /// \u{1f331}\uFE0F Admits a validated carrier and captures its byte-owner identity.
    pub fn start(source:&[u8],revision:u64,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(Option<Self>,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
        let header = parse_header(source, source.len(), INLINE_SOURCE_MAX_DECODED_BYTES)
            .map_err(|_| ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "invalid BRep carrier header"))?;
        let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()};
        if !effect.funds(demand,1)?{return Ok((None,Default::default()))}if !effect.performed(1)?{return Err(ValueError::invariant("claim capture work was not funded"))}
        let claim = CapturedClaim {
            bytes: [0; MAX_SOURCE_ID_BYTES],
            len: header.source_id_bytes,
            unit: header.unit,
            frame: header.frame,
            pack_offset: header.pack_offset(),
            pack_len: header.pack_bytes,
        };
        Ok((Some(Self{source:source.as_ptr() as usize,extent:source.len(),revision,claim:Some(claim),at:0,characters:0,non_whitespace:false,cancelled:false}),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }
    /// \u23ED\uFE0F Copies one byte only under the same retained source and revision.
    pub fn step(&mut self,source:&[u8],revision:u64,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
        if self.cancelled||self.source!=source.as_ptr() as usize||self.extent!=source.len()||self.revision!=revision{return Err(ValueError::invariant("BRep claim source changed"))}
        let claim=self.claim.as_mut().ok_or_else(||ValueError::invariant("BRep claim transferred"))?;if self.at==claim.len{return Ok(Default::default())}
        let rest=&source[SOURCE_CARRIER_HEADER_BYTES+self.at..SOURCE_CARRIER_HEADER_BYTES+claim.len];let width=match rest[0]{0..=0x7f=>1,0xc2..=0xdf=>2,0xe0..=0xef=>3,0xf0..=0xf4=>4,_=>return Err(ValueError::invariant("invalid BRep source ID UTF-8"))};
        if width>rest.len(){return Err(ValueError::invariant("truncated BRep source ID UTF-8"))}
        let text=std::str::from_utf8(&rest[..width]).map_err(|_|ValueError::invariant("invalid BRep source ID UTF-8"))?;let ch=text.chars().next().ok_or_else(||ValueError::invariant("empty BRep source ID"))?;
        let characters=self.characters+1;let non_whitespace=self.non_whitespace||!ch.is_whitespace();
        if characters>MAX_SOURCE_ID_CHARACTERS||(self.at+width==claim.len&&!non_whitespace){return Err(ValueError::invariant("invalid BRep source ID"))}
        let demand=RetirementDemand{copy_bytes:width+2*std::mem::size_of::<usize>()+1,depth:1,..Default::default()};
        if !effect.funds(demand,1)?{return Ok(Default::default())}if !effect.performed(1)?{return Err(ValueError::invariant("claim capture work was not funded"))}
        claim.bytes[self.at..self.at+width].copy_from_slice(&rest[..width]);self.at+=width;self.characters=characters;self.non_whitespace=non_whitespace;
        Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
    }
    /// \u2705\uFE0F The unchanged claimed ID has been completely captured.
    pub fn ready(&self)->bool{!self.cancelled&&self.non_whitespace&&self.claim.as_ref().is_some_and(|claim|self.at==claim.len)}
    /// \u{1f4e4}\uFE0F Transfers the complete fixed-size claim only after the caller funds its move.
    pub fn take(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(Option<CapturedClaim>,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
        if !self.ready(){return Err(ValueError::invariant("BRep claim is incomplete"))}
        let demand=RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<CapturedClaim>>(),depth:1,..Default::default()};
        if !effect.funds(demand,1)?{return Ok((None,Default::default()))}if !effect.performed(1)?{return Err(ValueError::invariant("claim transfer work was not funded"))}
        Ok((self.claim.take(),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }
    /// \u{1f6d1}\uFE0F Withholds partial metadata from publication.
    pub fn cancel(&mut self){self.cancelled=true}
}
