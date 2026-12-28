import {readFileSync,writeFileSync,mkdirSync,existsSync} from "node:fs";
import {createPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const root="✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep",parent=`${root}/🦀️.rs`,tests=`${root}/🧪️tests/🦀️.rs`,target=`${root}/📥️inline-carrier/🦀️.rs`;
const old=readFileSync(parent,"utf8"),oldTests=readFileSync(tests,"utf8"),anchor="#[path = \"📏️inline-budget/🦀️.rs\"]";
if(existsSync(target)||old.split(anchor).length!==2)throw Error("carrier baseline changed");
const source=String.raw`//! 📥️ Bounded borrowed SBRP carrier. Its source ID is a producer claim, not authenticated origin.
use super::{Frame, Unit, INLINE_SOURCE_MAX_DECODED_BYTES};
semio_framework_value::artifact_retire_leaf!(Unit);
semio_framework_value::artifact_retire_leaf!(Frame);

/// 📏️ Header, 256 four-byte UTF-8 code points and the bounded inline Pack.
pub const INLINE_CARRIER_MAX_BYTES: usize = 13 + 1024 + INLINE_SOURCE_MAX_DECODED_BYTES;

/// 📦️ A claimed source identity and its unmodified Pack, borrowed from an authorized picker loan.
#[derive(Debug, PartialEq, Eq)]
pub struct InlineCarrier<'a> { pub claimed_source_id: &'a str, pub unit: Unit, pub frame: Frame, pub pack: &'a [u8] }

/// 🚫️ The carrier is not a valid complete bounded SBRP envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidInlineCarrier;

/// ✅️ Checks the complete carrier without decoding its Pack or authenticating its claimed ID.
pub fn parse_inline_carrier(bytes: &[u8]) -> Result<InlineCarrier<'_>, InvalidInlineCarrier> {
    if bytes.len() < 13 || bytes.len() > INLINE_CARRIER_MAX_BYTES || &bytes[..5] != b"SBRP\x01" { return Err(InvalidInlineCarrier); }
    let unit = match bytes[5] { 1 => Unit::Metre, 2 => Unit::Millimetre, _ => return Err(InvalidInlineCarrier) };
    let frame = match bytes[6] { 1 => Frame::YUp, 2 => Frame::ZUp, _ => return Err(InvalidInlineCarrier) };
    let id_len = u16::from_le_bytes([bytes[7], bytes[8]]) as usize;
    let pack_len = u32::from_le_bytes([bytes[9], bytes[10], bytes[11], bytes[12]]) as usize;
    if id_len == 0 || id_len > 1024 || pack_len == 0 || pack_len > INLINE_SOURCE_MAX_DECODED_BYTES || 13usize.checked_add(id_len).and_then(|n| n.checked_add(pack_len)) != Some(bytes.len()) { return Err(InvalidInlineCarrier); }
    let id_end = 13 + id_len;
    let claimed_source_id = std::str::from_utf8(&bytes[13..id_end]).map_err(|_| InvalidInlineCarrier)?;
    if claimed_source_id.trim().is_empty() || claimed_source_id.chars().count() > 256 { return Err(InvalidInlineCarrier); }
    Ok(InlineCarrier { claimed_source_id, unit, frame, pack: &bytes[id_end..] })
}

/// 🪪️ A bounded producer claim retained separately from the picker loan and output identity.
#[derive(semio_framework_value::RetireOwned)]
pub struct CapturedClaim { bytes:[u8;1024], len:usize, pub unit:Unit, pub frame:Frame, pub pack_offset:usize, pub pack_len:usize }
impl CapturedClaim {
    /// 🏷️ The unchanged UTF-8 producer claim; this is not authenticated origin.
    pub fn source_id(&self)->&str{std::str::from_utf8(&self.bytes[..self.len]).expect("validated UTF-8 claim")}
}

/// 🧵️ Copies one claimed-ID scalar per funded turn while its source owner stays stable.
#[derive(semio_framework_value::RetireOwned)]
pub struct ClaimCapture { source:usize, extent:usize, revision:u64, claim:Option<CapturedClaim>, at:usize, characters:usize, non_whitespace:bool, cancelled:bool }
impl ClaimCapture {
    /// 🌱️ Admits a validated carrier and captures its byte-owner identity.
    pub fn start(source:&[u8],revision:u64,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(Option<Self>,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
        if source.len()<13||source.len()>INLINE_CARRIER_MAX_BYTES||&source[..5]!=b"SBRP\x01"{return Err(ValueError::invariant("invalid BRep carrier"))}
        let unit=match source[5]{1=>Unit::Metre,2=>Unit::Millimetre,_=>return Err(ValueError::invariant("invalid BRep unit"))};
        let frame=match source[6]{1=>Frame::YUp,2=>Frame::ZUp,_=>return Err(ValueError::invariant("invalid BRep frame"))};
        let len=u16::from_le_bytes([source[7],source[8]])as usize;let pack_len=u32::from_le_bytes([source[9],source[10],source[11],source[12]])as usize;
        if len==0||len>1024||pack_len==0||pack_len>INLINE_SOURCE_MAX_DECODED_BYTES||13usize.checked_add(len).and_then(|n|n.checked_add(pack_len))!=Some(source.len()){return Err(ValueError::invariant("invalid BRep extent"))}
        let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()};
        if !effect.funds(demand,1)?{return Ok((None,Default::default()))}if !effect.performed(1)?{return Err(ValueError::invariant("claim capture work was not funded"))}
        let claim=CapturedClaim{bytes:[0;1024],len,unit,frame,pack_offset:13+len,pack_len};
        Ok((Some(Self{source:source.as_ptr() as usize,extent:source.len(),revision,claim:Some(claim),at:0,characters:0,non_whitespace:false,cancelled:false}),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }
    /// ⏭️ Copies one byte only under the same retained source and revision.
    pub fn step(&mut self,source:&[u8],revision:u64,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
        if self.cancelled||self.source!=source.as_ptr() as usize||self.extent!=source.len()||self.revision!=revision{return Err(ValueError::invariant("BRep claim source changed"))}
        let claim=self.claim.as_mut().ok_or_else(||ValueError::invariant("BRep claim transferred"))?;if self.at==claim.len{return Ok(Default::default())}
        let rest=&source[13+self.at..13+claim.len];let width=match rest[0]{0..=0x7f=>1,0xc2..=0xdf=>2,0xe0..=0xef=>3,0xf0..=0xf4=>4,_=>return Err(ValueError::invariant("invalid BRep source ID UTF-8"))};
        if width>rest.len(){return Err(ValueError::invariant("truncated BRep source ID UTF-8"))}
        let text=std::str::from_utf8(&rest[..width]).map_err(|_|ValueError::invariant("invalid BRep source ID UTF-8"))?;let ch=text.chars().next().ok_or_else(||ValueError::invariant("empty BRep source ID"))?;
        let characters=self.characters+1;let non_whitespace=self.non_whitespace||!ch.is_whitespace();
        if characters>256||(self.at+width==claim.len&&!non_whitespace){return Err(ValueError::invariant("invalid BRep source ID"))}
        let demand=RetirementDemand{copy_bytes:width+2*std::mem::size_of::<usize>()+1,depth:1,..Default::default()};
        if !effect.funds(demand,1)?{return Ok(Default::default())}if !effect.performed(1)?{return Err(ValueError::invariant("claim capture work was not funded"))}
        claim.bytes[self.at..self.at+width].copy_from_slice(&rest[..width]);self.at+=width;self.characters=characters;self.non_whitespace=non_whitespace;
        Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
    }
    /// ✅️ The unchanged claimed ID has been completely captured.
    pub fn ready(&self)->bool{!self.cancelled&&self.non_whitespace&&self.claim.as_ref().is_some_and(|claim|self.at==claim.len)}
    /// 📤️ Transfers the complete fixed-size claim only after the caller funds its move.
    pub fn take(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(Option<CapturedClaim>,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
        if !self.ready(){return Err(ValueError::invariant("BRep claim is incomplete"))}
        let demand=RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<CapturedClaim>>(),depth:1,..Default::default()};
        if !effect.funds(demand,1)?{return Ok((None,Default::default()))}if !effect.performed(1)?{return Err(ValueError::invariant("claim transfer work was not funded"))}
        Ok((self.claim.take(),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }
    /// 🛑️ Withholds partial metadata from publication.
    pub fn cancel(&mut self){self.cancelled=true}
}
`;
const test=String.raw`
#[test]
fn inline_carrier_preserves_real_pack_and_rejects_malformed_envelopes() {
    let pack = include_bytes!("../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio");
    let id = b"cad-source-revision-2";
    let mut carrier = b"SBRP\x01\x02\x02".to_vec();
    carrier.extend_from_slice(&(id.len() as u16).to_le_bytes());
    carrier.extend_from_slice(&(pack.len() as u32).to_le_bytes());
    carrier.extend_from_slice(id); carrier.extend_from_slice(pack);
    let parsed = parse_inline_carrier(&carrier).unwrap();
    assert_eq!(parsed.claimed_source_id, "cad-source-revision-2");
    assert_eq!(parsed.unit, Unit::Millimetre); assert_eq!(parsed.frame, Frame::ZUp); assert_eq!(parsed.pack, pack);
    assert!(parse_inline_carrier(&carrier[..carrier.len()-1]).is_err());
    let mut bad = carrier.clone(); bad.push(0); assert!(parse_inline_carrier(&bad).is_err());
    let mut bad = carrier.clone(); bad[5] = 3; assert!(parse_inline_carrier(&bad).is_err());
    let mut bad = carrier.clone(); bad[13] = 0xff; assert!(parse_inline_carrier(&bad).is_err());
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:8192,maximum_capacity_bytes:8192,maximum_release_bytes:8192,maximum_depth:8};let mut wallet=AuthoringWallet::new(grant,1<<20);
    let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};let(turn,_)=wallet.run_settled(denied,1,|effect|{let result=ClaimCapture::start(&carrier,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.unwrap().0.is_none());
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=ClaimCapture::start(&carrier,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,progress)=turn.result.unwrap();wallet.post(progress).unwrap();let mut work=work.unwrap();
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.step(&carrier,8,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());
    while !work.ready(){let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.step(&carrier,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(claim,progress)=turn.result.unwrap();wallet.post(progress).unwrap();let claim=claim.unwrap();assert_eq!(claim.source_id(),"cad-source-revision-2");assert_eq!(&carrier[claim.pack_offset..],pack);
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=ClaimCapture::start(&carrier,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,progress)=turn.result.unwrap();wallet.post(progress).unwrap();let mut cancelled=work.unwrap();cancelled.cancel();assert!(!cancelled.ready());let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=cancelled.take(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());
    let unicode="😀".repeat(256);let mut wide=b"SBRP\x01\x02\x02".to_vec();wide.extend_from_slice(&(unicode.len() as u16).to_le_bytes());wide.extend_from_slice(&(pack.len() as u32).to_le_bytes());wide.extend_from_slice(unicode.as_bytes());wide.extend_from_slice(pack);
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=ClaimCapture::start(&wide,9,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,progress)=turn.result.unwrap();wallet.post(progress).unwrap();let mut work=work.unwrap();
    while !work.ready(){let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.step(&wide,9,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(claim,progress)=turn.result.unwrap();wallet.post(progress).unwrap();assert_eq!(claim.unwrap().source_id(),unicode);
}
`;
const next=old.replace(anchor,'#[path = "📥️inline-carrier/🦀️.rs"]\nmod inline_carrier;\npub use inline_carrier::{parse_inline_carrier, CapturedClaim, ClaimCapture, InlineCarrier, InvalidInlineCarrier, INLINE_CARRIER_MAX_BYTES};\n\n'+anchor);
const out=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated/brep-inline-carrier.patch");mkdirSync(dirname(out),{recursive:true});writeFileSync(out,createPatch(parent,old,next,"live","proposed")+createPatch(target,"",source,"/dev/null","proposed")+createPatch(tests,oldTests,oldTests+test,"live","proposed"));console.log(`staged ${out}`);
