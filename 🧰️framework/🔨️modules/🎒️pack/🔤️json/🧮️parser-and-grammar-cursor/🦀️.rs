//! 🧮️ Parser and grammar cursor: whole-document parsing, the retained grammar cursor with its frames and the value projection with its retirement owners. See [`super`].

use super::*;
use semio_framework_pack_json_member_index::{
    allocate_vector as effect_vec, charge as charged, release as release_candidate,
    release_demand, reserve as json_candidate_slot, reserve_demand as json_candidate_demand,
    Candidates as JsonCandidates, MemberIndex, Selection,
};

pub fn parse(input: &str, policy: JsonMemberPolicy) -> Result<Value, JsonError> {
    parse_observing(input, policy, &|| false)
}

/// 🛑️ Decodes a document and observes cancellation between bounded work slices.
pub fn parse_observing(input: &str, policy: JsonMemberPolicy, cancelled: &dyn Fn() -> bool) -> Result<Value, JsonError> {
    parse_reporting(input, policy, usize::MAX, &mut |_| {
        if cancelled() { Err(ValueError::literal(ValueRefusalKind::Canceled, "JSON parse cancelled")) }
        else { Ok(()) }
    })
}

/// 📊️ Decodes directly into intrinsic values, reporting the authenticated source prefix between bounded turns.
pub fn parse_dsl_value_reporting(
    input: &str, policy: JsonMemberPolicy, maximum_capacity_bytes: usize,
    observe: &mut dyn FnMut(usize) -> Result<(), ValueError>,
) -> Result<DslValue, JsonError> {
    parse_reporting(input, policy, maximum_capacity_bytes, observe)
}

fn parse_reporting<V: JsonParsedValue>(
    input: &str, policy: JsonMemberPolicy, maximum_capacity_bytes: usize,
    observe: &mut dyn FnMut(usize) -> Result<(), ValueError>,
) -> Result<V, JsonError> {
    let nodes = input.len().saturating_add(16);
    let bytes = nodes.saturating_mul(4096).min(isize::MAX as usize);
    let stock = RetainedCloneGrant {
        maximum_items: nodes.saturating_mul(64), maximum_copy_bytes: bytes,
        maximum_capacity_bytes: bytes.min(maximum_capacity_bytes), maximum_release_bytes: bytes,
        maximum_depth: MAX_DEPTH as usize + 4,
    };
    parse_with_budget(input, policy, stock, (nodes as u128).saturating_mul(64), observe)
}

fn parse_with_budget<V: JsonParsedValue>(
    input: &str, policy: JsonMemberPolicy, stock: RetainedCloneGrant, work: u128,
    observe: &mut dyn FnMut(usize) -> Result<(), ValueError>,
) -> Result<V, JsonError> {
    let mut cursor = JsonGrammarCursor::<V>::new(policy);
    let mut accepted = |_| true;
    let mut control = semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(stock.maximum_capacity_bytes, &mut accepted);
    let mut wallet = semio_framework_value::retained_clone::AuthoringWallet::new(stock, work);
    observe(0)?;
    loop {
        let remaining = wallet.remaining();
        let units = wallet.remaining_work().min(4096) as u64;
        if units == 0 || remaining.maximum_items == 0 {
            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "JSON parse budget exhausted before completion").into());
        }
        let grant = RetainedCloneGrant { maximum_items: remaining.maximum_items.min(4096), ..remaining };
        let turn = wallet.run(grant, units, |effect| cursor.step(input, units as usize, &mut control, effect))?
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "JSON parse work quote was not admitted"))?;
        wallet.post(cursor.normal_step_progress())?;
        let output = turn.output?;
        observe(cursor.position())?;
        if let Some(value) = output { return Ok(value); }
        if cursor.last_turn_work() == 0 && cursor.normal_step_progress() == RetainedCloneProgress::default() {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Remaining JSON parse grant cannot admit the next step").into());
        }
    }
}

#[cfg(test)]
#[test]
fn one_shot_parser_finishes_or_refuses_its_remaining_budget() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🎟️normal/whole-document-budget.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let input = case["input"].as_str().unwrap();
        let oracle: serde_json::Value = serde_json::from_str(input).unwrap();
        let bytes = case["bytes"].as_u64().unwrap() as usize;
        let stock = RetainedCloneGrant { maximum_items: case["items"].as_u64().unwrap() as usize,
            maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: bytes, maximum_depth: MAX_DEPTH as usize + 4 };
        let result = parse_with_budget(input, JsonMemberPolicy::Reject, stock, case["work"].as_u64().unwrap().into(), &mut |_| Ok(()));
        match case["outcome"].as_str().unwrap() {
            "value" => assert_eq!(crate::to_string(&result.unwrap()), oracle.to_string()),
            "work" => assert!(matches!(result, Err(JsonError::Native(ref error)) if error.kind == ValueRefusalKind::WorkLimit), "{result:?}"),
            "capacity" => assert!(matches!(result, Err(JsonError::Native(ref error)) if error.kind == ValueRefusalKind::OwnershipLimit), "{result:?}"),
            other => panic!("unknown outcome {other}"),
        }
    }
}

pub fn parse_bytes(input: &[u8], policy: JsonMemberPolicy) -> Result<Value, JsonError> {
    let text = std::str::from_utf8(input).map_err(|_| JsonError::InvalidUtf8)?;
    parse(text, policy)
}

#[cfg(test)]
#[test]
fn unsorted_members_have_bounded_work_and_preserve_original_order() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🎟️normal/member-index.json")).unwrap();
    for row in fixture["replacements"].as_array().unwrap() {
        let source = row["source"].as_str().unwrap();
        let oracle: serde_json::Value = serde_json::from_str(source).unwrap();
        let value = parse(source, JsonMemberPolicy::Replace).unwrap();
        let original: Vec<_> = value.as_object().unwrap().iter().map(|(key, _)| key).collect();
        assert_eq!(serde_json::to_value(original).unwrap(), row["order"]);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&crate::to_string(&value)).unwrap(), oracle);
        let offset = source.find(row["duplicateToken"].as_str().unwrap()).unwrap();
        assert!(matches!(parse(source, JsonMemberPolicy::Reject),
            Err(JsonError::DuplicateMember { name, offset: found }) if name == row["duplicate"].as_str().unwrap() && found == offset));
    }
    let budget = &fixture["budget"];
    let count = budget["rows"].as_u64().unwrap() as usize;
    let width = budget["width"].as_u64().unwrap() as usize;
    let prefix = budget["prefix"].as_str().unwrap();
    let mut source = String::from("{");
    for i in (0..count).rev() {
        use std::fmt::Write as _;
        if i + 1 < count { source.push(','); }
        write!(&mut source, "\"{prefix}{i:0width$}\":{i}").unwrap();
    }
    source.push('}');
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26,
        maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: MAX_DEPTH as usize + 4 };
    let parsed = parse_with_budget(&source, JsonMemberPolicy::Reject, stock, budget["maximumWork"].as_u64().unwrap().into(), &mut |_| Ok(())).unwrap();
    assert_eq!(crate::to_string(&parsed), source);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&source).unwrap().as_object().unwrap().len(), count);
}

pub(super) fn normal_permit(demand:RetirementDemand,grant:RetainedCloneGrant,started:bool)->Result<bool,ValueError>{
    if grant.maximum_items==0{return Ok(false);}
    if grant.maximum_depth<demand.depth&&started{return Ok(false);}
    if grant.maximum_depth<demand.depth{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"JSON normal frontier exceeds original admitted depth"));}
    Ok(demand.copy_bytes<=grant.maximum_copy_bytes&&demand.capacity_bytes<=grant.maximum_capacity_bytes&&demand.release_bytes<=grant.maximum_release_bytes)
}

pub(super) fn normal_remaining(grant:RetainedCloneGrant,progress:RetainedCloneProgress)->Result<RetainedCloneGrant,ValueError>{
    if !progress.fits(grant){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"JSON original normal receipt exceeded its caller grant"));}
    Ok(RetainedCloneGrant{maximum_items:grant.maximum_items-progress.copied_items,maximum_copy_bytes:grant.maximum_copy_bytes-progress.copied_bytes,maximum_capacity_bytes:grant.maximum_capacity_bytes-progress.retained_capacity_bytes,maximum_release_bytes:grant.maximum_release_bytes-progress.released_bytes,..grant})
}

const KEY_SEARCH: u8 = 6;

#[doc(hidden)]
pub struct JsonFrame<V:JsonParsedValue> {
    pub object: bool, pub state: u8, item_count:u64, pub values: JsonCandidates<V>, pub entries: JsonCandidates<(String,V)>,
    pub key: Option<String>, key_offset: usize, index: MemberIndex, pub compare: usize, pub(super) duplicate: Option<usize>,
    pub array:Vec<V>, pub(super) members:Vec<(String,V)>, pub(super) admitted:bool, pub(super) reverse:usize,
}

#[doc(hidden)]
pub struct JsonStringScan {pub start:usize,pub position:usize,pub bytes:usize,pub output:Vec<u8>,pending_scalar:u32,pending_width:u8,pending_index:u8,writing:bool,pub(super) admitted:bool}

impl JsonStringScan{
    pub(super) fn next_byte(&self)->u8{let scalar=self.pending_scalar;let width=self.pending_width;let index=self.pending_index;if width==1{return scalar as u8}if index==0{return match width{2=>0xc0|(scalar>>6)as u8,3=>0xe0|(scalar>>12)as u8,_=>0xf0|(scalar>>18)as u8}}0x80|((scalar>>(6*u32::from(width-index-1)))&63)as u8}
    fn write_byte(&mut self,receipt:&mut RetainedCloneProgress)->Result<(),JsonError>{if self.output.len()>=self.bytes{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"JSON string changed after admission").into())}self.output.push(self.next_byte());self.pending_index+=1;receipt.copied_bytes=1;Ok(())}
}

#[doc(hidden)]
pub enum JsonLexeme { String(JsonStringScan), Number(NumberScan) }

pub type JsonParseCursor=JsonGrammarCursor<Value>;

const OWNED_TURN_UNITS: usize = 256;

pub struct JsonGrammarCursor<V:JsonParsedValue> {
    #[doc(hidden)] pub position: usize, validated_position:usize, #[doc(hidden)] pub limits:JsonReadLimits, #[doc(hidden)] pub policy: JsonMemberPolicy, #[doc(hidden)] pub frames: JsonCandidates<JsonFrame<V>>, #[doc(hidden)] pub lexeme: Option<JsonLexeme>,
    #[doc(hidden)] pub pending: Option<V>, #[doc(hidden)] pub result: Option<V>, retired: JsonCandidates<V>, obsolete:Option<V>, pub(super) complete: bool, pub(super) normal_step_progress:RetainedCloneProgress, normal_step_work:u64, copy_ceiling:usize, maximum_bulk_bytes:usize,
}

impl<V:JsonParsedValue> JsonGrammarCursor<V> {
    pub fn new(policy: JsonMemberPolicy) -> Self { Self { position:0, validated_position:0, limits:JsonReadLimits{maximum_bytes:u64::MAX,maximum_allocation_bytes:usize::MAX,maximum_depth:MAX_DEPTH as usize,maximum_items:u64::MAX}, policy, frames:Default::default(), lexeme:None, pending:None, result:None, retired:Default::default(),obsolete:None,complete:false,normal_step_progress:Default::default(),normal_step_work:0,copy_ceiling:usize::MAX,maximum_bulk_bytes:usize::MAX } }
    /// 🧮️ Bounds one normal turn's copied bytes by the caller's own grant, which a widened effect grant may exceed.
    /// ⏱️ Caps each bulk run and ends the current turn after one bounded run.
    pub fn bound_bulk_bytes(&mut self, maximum: usize) { self.maximum_bulk_bytes = maximum.max(1); }
    pub fn bulk_byte_limit(&self) -> usize { self.maximum_bulk_bytes }
    pub fn bound_copy_bytes(&mut self,ceiling:usize){self.copy_ceiling=ceiling}
    pub fn position(&self) -> usize { self.position }
    pub fn is_complete(&self) -> bool { self.complete }
    /// ⛽️ Quotes one admitted nonnumeric turn with bulk and units bounded to one.
    pub fn paid_nonnumeric_work(&self) -> Option<u64> { (!self.complete && !matches!(&self.lexeme, Some(JsonLexeme::Number(_)))).then_some(1) }
    /// 🔬️ Reports how many source bytes the scalar validation frontier has already covered.
    pub fn validated_position(&self) -> usize { self.validated_position }
    pub fn phase(&self)->&'static str {match &self.lexeme {Some(JsonLexeme::String(scan))=>if scan.writing {"materialize-string"}else {"measure-string"},Some(JsonLexeme::Number(_))=>"number",None=>match self.frames.last(){Some(frame) if frame.state==8=>if frame.object {"materialize-object"}else {"materialize-array"},Some(frame)=>if frame.object {"collect-object"}else {"collect-array"},None=>"grammar"}}}
    pub fn normal_step_progress(&self)->RetainedCloneProgress{self.normal_step_progress}
    pub fn last_turn_work(&self)->u64{self.normal_step_work}
    /// 🔡️ Quotes scalar validation units guaranteed to precede grammar even when each scalar uses four bytes.
    pub fn validation_work_units(&self,source_bytes:usize)->usize{source_bytes.saturating_sub(self.validated_position)/char::MAX.len_utf8()}

    fn ordinary_string_tail<'source>(&self, input: &'source [u8]) -> Option<(&'source [u8], bool)> {
        if self.validated_position != input.len() {
            return None;
        }
        let Some(JsonLexeme::String(scan)) = &self.lexeme else { return None };
        let tail = if scan.writing {
            if !scan.admitted || scan.pending_index < scan.pending_width {
                return None;
            }
            let tail = input.get(scan.position..)?;
            let remaining = scan.bytes.min(scan.output.capacity()).checked_sub(scan.output.len())?;
            &tail[..tail.len().min(remaining)]
        } else {
            input.get(self.position..)?
        };
        tail.first().copied().filter(|&byte| ordinary_string_byte(byte))?;
        Some((tail, scan.writing))
    }

    /// 📊️ Quotes bounded work and additional copied bytes for one contiguous owned-source string turn.
    #[doc(hidden)]
    pub fn owned_turn_quote(&self, input: &[u8], maximum_units: usize, maximum_copy_bytes: usize) -> (usize, usize) {
        let maximum_units = maximum_units.min(OWNED_TURN_UNITS);
        if maximum_units <= 1 {
            return (maximum_units, 0);
        }
        if let Some((tail, writing)) = self.ordinary_string_tail(input) {
            let mut units = maximum_units.min(tail.len());
            if writing {
                units = units.min(maximum_copy_bytes);
            }
            if units > 1 {
                return (units, if writing { units } else { 0 });
            }
        }
        (self.validation_work_units(input.len()).max(1).min(maximum_units), 0)
    }

    /// 🧵️ Runs a bounded ordinary ASCII prefix under one owned-source effect.
    #[doc(hidden)]
    pub fn step_owned_source(&mut self, input: &[u8], maximum_units: usize, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<V>, JsonError> {
        self.normal_step_work = 0;
        self.normal_step_progress = Default::default();
        let available = maximum_units.min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));
        if available == 0 {
            return Ok(None);
        }
        let run = if available > 1 { self.ordinary_string_tail(input) } else { None };
        let Some((tail, writing)) = run else {
            return self.step_source(input, available, control, effect, false);
        };
        let grant = effect.grant();
        let limit = available.min(OWNED_TURN_UNITS).min(grant.maximum_items).min(tail.len());
        let limit = if writing { limit.min(grant.maximum_copy_bytes) } else { limit };
        if limit == 0 || !normal_permit(RetirementDemand { depth: self.frames.len() + 1, ..Default::default() }, grant, false)? {
            return Ok(None);
        }
        control.checkpoint()?;
        control.admit_turn_capacity(grant.maximum_capacity_bytes)?;
        let length = tail[..limit].iter().copied().take_while(|&byte| ordinary_string_byte(byte)).count();
        let admitted = effect.performed(length as u64)?;
        self.normal_step_work = effect.performed_work() as u64;
        if !admitted {
            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "JSON string run work exceeded its original authority").into());
        }
        let Some(JsonLexeme::String(scan)) = &mut self.lexeme else { unreachable!() };
        let copied_bytes = if writing {
            scan.output.extend_from_slice(&tail[..length]);
            scan.position += length;
            length
        } else {
            scan.bytes = scan.bytes.checked_add(length).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "JSON string size overflow"))?;
            self.position += length;
            0
        };
        self.normal_step_progress = RetainedCloneProgress { copied_items: length, copied_bytes, ..Default::default() };
        control.advance(length).map_err(|error| error.with_retained_progress(self.normal_step_progress))?;
        Ok(None)
    }

    pub fn paid_number_history(&self, next: Option<u8>) -> Result<(bool, Option<(usize, usize)>), ValueError> { match &self.lexeme { Some(JsonLexeme::Number(number)) => Ok(number.paid_history_for_next(next)), _ => Err(ValueError::invariant("JSON grammar is not at a numeric frontier")) } }
    /// 📍️ Source offset whose bounded token lookahead is needed for the next paid quotation.
    pub fn paid_quote_position(&self) -> usize {
        match &self.lexeme { Some(JsonLexeme::String(scan)) if scan.writing => scan.position, _ => self.position }
    }

    pub fn normal_step_demands<S:JsonReadSource+?Sized>(&self,input:&S)->Result<RetirementDemand,JsonError>{
        if self.validated_position<input.byte_len(){return Ok(RetirementDemand{depth:1,..Default::default()});}
        let mut demand=RetirementDemand{depth:self.frames.len()+1,..Default::default()};
        if self.obsolete.is_some(){json_candidate_demand(&self.retired,&mut demand)?;return Ok(demand);}
        if let Some(frame)=self.frames.last().filter(|frame|frame.state==8){
            if !frame.index.is_drained(){frame.index.drain_demand(&mut demand)?;}
            else if !frame.admitted{demand.capacity_bytes=if frame.object{frame.entries.len()*size_of::<(String,V)>()}else{frame.values.len()*size_of::<V>()};}
            else if frame.object&&!frame.entries.is_empty(){demand.depth=demand.depth.max(frame.entries.next_pop_depth_demand().map_err(ValueError::from)?);}
            else if !frame.object&&!frame.values.is_empty(){demand.depth=demand.depth.max(frame.values.next_pop_depth_demand().map_err(ValueError::from)?);}
            else if frame.entries.is_empty()&&frame.values.is_empty(){
                if !frame.entries.terminal_is_empty(){release_demand(&frame.entries,&mut demand)?;}
                else if !frame.values.terminal_is_empty(){release_demand(&frame.values,&mut demand)?;}
            }
            return Ok(demand);
        }
        if self.pending.is_some(){if let Some(frame)=self.frames.last(){if let Some(index)=frame.duplicate{json_candidate_demand(&self.retired,&mut demand)?;if self.retired.has_reserved_slot(){demand.depth=demand.depth.max(frame.entries.next_get_depth_demand(index).map_err(ValueError::from)?);}}else if frame.object{json_candidate_demand(&frame.entries,&mut demand)?;}else{json_candidate_demand(&frame.values,&mut demand)?;}}return Ok(demand);}
        if self.lexeme.is_none()&&self.result.is_none()&&self.frames.last().map_or(true,|frame|if frame.object{frame.state==4}else{matches!(frame.state,0|2)})&&matches!(input.byte_at(self.position),Some(b'{'|b'[')){self.admit_container_depth()?;}
        if let Some(frame)=self.frames.last().filter(|frame|frame.state==KEY_SEARCH){frame.index.demand(&frame.entries,&mut demand)?;return Ok(demand);}
        if let Some(JsonLexeme::String(scan))=&self.lexeme{
            if scan.writing&&!scan.admitted{demand.capacity_bytes=scan.bytes;}
            else if scan.writing{let mut position=scan.position;demand.copy_bytes=if scan.pending_index<scan.pending_width{1}else{usize::from(borrowed_read_source::json_character(input,&mut position)?.is_some())};}
        }else if self.lexeme.is_none()&&matches!(input.byte_at(self.position),Some(b'{'|b'[')){json_candidate_demand(&self.frames,&mut demand)?;}
        Ok(demand)
    }
    pub fn step(&mut self,input:&str,maximum_units:usize,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<V>,JsonError>{
        self.step_source(input,maximum_units,control,effect,true)
    }
    pub fn step_source<S:JsonReadSource+?Sized>(&mut self,input:&S,maximum_units:usize,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,known_utf8:bool)->Result<Option<V>,JsonError>{self.step_source_funded(input,maximum_units,control,effect,known_utf8,0)}
    /// 🧮️ Runs one source turn with additional work admitted immediately before its source operation.
    pub fn step_source_funded<S:JsonReadSource+?Sized>(&mut self,input:&S,maximum_units:usize,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,known_utf8:bool,extra_work:u64)->Result<Option<V>,JsonError>{
        if extra_work != 0 && maximum_units > 1 { return Err(ValueError::invariant("JSON funded source work requires one turn").into()); }
        let grant=effect.grant();self.normal_step_progress=Default::default();
        self.normal_step_work=0;
        let result=(||{
        let mut left=maximum_units;
        while left>0{
            let remaining=normal_remaining(grant,self.normal_step_progress)?;let remaining=if self.copy_ceiling==usize::MAX{remaining}else{RetainedCloneGrant{maximum_copy_bytes:remaining.maximum_copy_bytes.min(self.copy_ceiling.saturating_sub(self.normal_step_progress.copied_bytes)).saturating_sub(size_of::<Option<V>>()),..remaining}};let demand=self.normal_step_demands(input)?;
            if !normal_permit(demand,remaining,self.normal_step_progress!=RetainedCloneProgress::default())?{break;}
            control.checkpoint()?;
            if self.complete{if self.result.is_some(){let work=self.normal_step_work.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"JSON grammar work counter overflow"))?;self.normal_step_progress=self.normal_step_progress.checked_add(RetainedCloneProgress{copied_items:1,..Default::default()})?;self.normal_step_work=work;}return Ok(self.result.take());}
            control.admit_turn_capacity(remaining.maximum_capacity_bytes)?;
            if extra_work != 0 && (effect.remaining_work_units()? < extra_work || !effect.performed(extra_work)?) { break; }
            let (run,run_bytes,run_items)=self.bulk_run(input,left,remaining);
            if run>0{
                let work=self.normal_step_work.checked_add(run_items as u64).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"JSON grammar work counter overflow"))?;
                self.normal_step_progress=self.normal_step_progress.checked_add(RetainedCloneProgress{copied_items:run_items,copied_bytes:run_bytes,..Default::default()})?;
                self.normal_step_work=work;
                normal_remaining(grant,self.normal_step_progress)?;
                control.advance(run)?;
                left-=run_items;
                if self.maximum_bulk_bytes != usize::MAX { break; }
                continue;
            }
            left-=1;
            let next_work=self.normal_step_work.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"JSON grammar work counter overflow"))?;
            let mut receipt=RetainedCloneProgress{copied_items:1,..Default::default()};
            let operation_result=(||{
                if self.validated_position<input.byte_len(){if known_utf8{self.validated_position=input.byte_len();}else{let character=borrowed_read_source::character(input,self.validated_position)?;self.validated_position+=character.len_utf8();}Ok(())}
                else{control.scoped_maximum(self.limits.maximum_allocation_bytes,|control|self.advance(input,control,&mut effect.nested(remaining),&mut receipt))}
            })();
            self.normal_step_work=next_work;
            self.normal_step_progress=self.normal_step_progress.checked_add(receipt)?;
            operation_result?;
            normal_remaining(grant,self.normal_step_progress)?;
            control.step()?;
            if self.complete{return Ok(self.result.take());}
            if effect.actual().is_some(){break;}
        }
        Ok(None)
        })();
        let done=effect.performed_work();let owed=u128::from(self.normal_step_work);let result=if done>owed{self.normal_step_work=u64::try_from(done).unwrap_or(u64::MAX);result}else{match u64::try_from(owed-done){Ok(0)=>result,Ok(units)=>match effect.performed(units){Ok(true)=>result,Ok(false)=>result.and(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"JSON grammar work exceeded its original authority").into())),Err(error)=>result.and(Err(error.into()))},Err(_)=>result.and(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"JSON grammar work does not fit one original unit").into()))}};
        match result{
            Err(JsonError::Native(error))=>{
                Err(JsonError::Native(error.with_retained_progress(self.normal_step_progress)))
            },
            result=>result,
        }
    }
    /// 🏃️ Consumes a run of plain grammar steps (ordinary string bytes, digits, whitespace) that each carry the same one-unit quote, so a document costs its bytes once rather than a full metering round per byte; returns the steps and copied bytes.
    fn bulk_run<S:JsonReadSource+?Sized>(&mut self,input:&S,limit:usize,remaining:RetainedCloneGrant)->(usize,usize,usize){
        let page=semio_framework_value::retained_clone::RETAINED_CLONE_BULK_PAGE_BYTES;
        let limit=limit.min(remaining.maximum_items);
        if limit==0||remaining.maximum_depth<self.frames.len()+1||self.complete||self.obsolete.is_some()||self.pending.is_some()||self.result.is_some()||self.frames.last().is_some_and(|frame|matches!(frame.state,8)){return (0,0,0);}
        if self.validated_position<input.byte_len(){
            let end=input.byte_len().min(self.validated_position.saturating_add(limit.saturating_mul(page).min(self.maximum_bulk_bytes)));
            let mut count=0;
            while self.validated_position+count<end&&input.byte_at(self.validated_position+count).is_some_and(|byte|byte<0x80){count+=1;}
            self.validated_position+=count;
            return (count,0,count.div_ceil(page));
        }
        match &mut self.lexeme{
            Some(JsonLexeme::String(scan)) if scan.writing=>{
                if !scan.admitted||scan.pending_index<scan.pending_width{return (0,0,0);}
                let limit=limit.saturating_mul(page).min(self.maximum_bulk_bytes).min(remaining.maximum_copy_bytes).min(scan.bytes.saturating_sub(scan.output.len()));
                let mut count=0;
                while count<limit{match input.byte_at(scan.position){Some(byte) if ordinary_string_byte(byte)=>{scan.output.push(byte);scan.position+=1;count+=1;scan.pending_scalar=u32::from(byte);},_=>break}}
                if count>0{scan.pending_width=1;scan.pending_index=1;}
                (count,count,count.div_ceil(page))
            },
            Some(JsonLexeme::String(scan))=>{
                let limit=limit.saturating_mul(page).min(self.maximum_bulk_bytes);let mut count=0;
                while count<limit&&input.byte_at(self.position+count).is_some_and(ordinary_string_byte){count+=1;}
                scan.bytes+=count;self.position+=count;
                (count,0,count.div_ceil(page))
            },
            Some(JsonLexeme::Number(number))=>{
                let mut count=0;
                while count<limit{let mut next=*number;if !matches!(next.step(input),Ok(None)){break;}*number=next;count+=1;}
                self.position=number.position;
                (count,0,count)
            },
            None=>{
                if self.frames.last().is_some_and(|frame|frame.state==KEY_SEARCH){return (0,0,0);}
                let mut count=0;
                while count<limit&&matches!(input.byte_at(self.position+count),Some(b' '|b'\t'|b'\n'|b'\r')){count+=1;}
                self.position+=count;
                (count,0,count)
            },
        }
    }
    pub(super) fn advance<S:JsonReadSource+?Sized>(&mut self,input:&S,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,receipt:&mut RetainedCloneProgress)->Result<(),JsonError> {
        if self.obsolete.is_some() {
            if !json_candidate_slot(&mut self.retired,control,effect,receipt)? {return Ok(());}
            self.retired.push_reserved(self.obsolete.take().unwrap()).unwrap_or_else(|_|unreachable!());return Ok(());
        }
        if self.frames.last().is_some_and(|frame|frame.state==8) {return self.materialize_frame(control,effect,receipt);}
        if self.pending.is_some() {
            if let Some(frame)=self.frames.last_mut() {
                if frame.object {
                    if let Some(index)=frame.duplicate {
                        if !json_candidate_slot(&mut self.retired,control,effect,receipt)? {return Ok(());}
                        let old=std::mem::replace(&mut frame.entries.get_mut(index).unwrap().1,self.pending.take().unwrap());self.retired.push_reserved(old).unwrap_or_else(|_|unreachable!());self.obsolete=frame.key.take().map(V::json_string);frame.duplicate=None;
                    } else {
                        if !json_candidate_slot(&mut frame.entries,control,effect,receipt)? {return Ok(());}
                        frame.entries.push_reserved((frame.key.take().unwrap(),self.pending.take().unwrap())).unwrap_or_else(|_|unreachable!());
                    }
                    frame.state=5;
                } else {
                    if !json_candidate_slot(&mut frame.values,control,effect,receipt)? {return Ok(());}
                    frame.values.push_reserved(self.pending.take().unwrap()).unwrap_or_else(|_|unreachable!());frame.state=1;
                }
            } else {self.result=self.pending.take();}
            return Ok(());
        }
        if let Some(lexeme)=&mut self.lexeme {
            match lexeme {
                JsonLexeme::String(scan)=>{
                    if scan.writing && !scan.admitted {if scan.bytes!=0{if effect.actual().is_some(){return Err(ValueError::invariant("JSON string allocation attempt is occupied").into())}let reserved=scan.output.try_reserve_exact(scan.bytes);*effect.actual()=Some(if reserved.is_ok(){scan.output.capacity()}else{0});reserved.map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"JSON string allocation failed"))?;if let Err(error)=charged(control,scan.bytes){scan.output=Vec::new();*effect.actual()=Some(0);return Err(error.into())}}receipt.retained_capacity_bytes=scan.output.capacity();scan.admitted=true;return Ok(());}
                    if scan.writing&&scan.pending_index<scan.pending_width{scan.write_byte(receipt)?;return Ok(());}
                    let mut position=if scan.writing{scan.position}else{self.position};
                    let character=borrowed_read_source::json_character(input,&mut position)?;
                    if scan.writing{scan.position=position;}else{self.position=position;}
                    if let Some(character)=character {
                        if scan.writing {scan.pending_scalar=character as u32;scan.pending_width=character.len_utf8()as u8;scan.pending_index=0;scan.write_byte(receipt)?;}else {scan.bytes=scan.bytes.checked_add(character.len_utf8()).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"JSON string size overflow"))?;}
                        return Ok(());
                    }
                    if !scan.writing {scan.writing=true;scan.position=scan.start;return Ok(());}
                    if scan.output.len()!=scan.bytes {return Err(ValueError::new(ValueRefusalKind::InvariantViolated,"JSON string changed after measurement").into());}
                    let Some(JsonLexeme::String(scan))=self.lexeme.take() else {unreachable!()};let text=unsafe{String::from_utf8_unchecked(scan.output)};
                    if let Some(frame)=self.frames.last_mut().filter(|frame|frame.object && matches!(frame.state,0|2)) {
                        frame.key=Some(text);
                        frame.index.begin();
                        frame.state=KEY_SEARCH;
                        frame.compare=0;
                        frame.duplicate=None;
                    }
                    else {self.pending=Some(V::json_string(text));}
                },
                JsonLexeme::Number(number)=>{
                    if let Some(value)=number.step(input)? {self.position=number.position;self.lexeme=None;self.pending=Some(V::json_number(value));}
                    else {self.position=number.position;}
                },
            }
            return Ok(());
        }
        if let Some(frame)=self.frames.last_mut().filter(|frame|frame.state==KEY_SEARCH) {
            match frame.index.advance(&frame.entries,frame.key.as_ref().unwrap(),&mut frame.compare,control,effect,receipt)? {
                Selection::Pending => {}
                Selection::New => frame.state=3,
                Selection::Existing(index) => {
                    if self.policy==JsonMemberPolicy::Reject {return Err(JsonError::DuplicateMember {name:frame.key.take().unwrap(),offset:frame.key_offset});}
                    frame.duplicate=Some(index);
                    frame.state=3;
                }
            }
            return Ok(());
        }
        let byte=input.byte_at(self.position);
        if matches!(byte,Some(b' '|b'\t'|b'\n'|b'\r')) {self.position+=1;return Ok(());}
        if self.result.is_some() {if byte.is_some() {return Err(JsonError::TrailingData(self.position));}self.complete=true;return Ok(());}
        let error=||JsonError::UnexpectedByte {found:byte.unwrap_or(0),offset:self.position};
        let Some(byte)=byte else {return Err(JsonError::UnexpectedEof)};
        if let Some(frame)=self.frames.last_mut() {
            if frame.object {
                match frame.state {
                    0|2=>{if byte==b'}' && frame.state==0 {self.close_frame();return Ok(());}if byte!=b'"' {return Err(error());}frame.key_offset=self.position;},
                    3=>{if byte!=b':' {return Err(error());}frame.state=4;self.position+=1;return Ok(());},
                    5=>{if byte==b'}' {self.close_frame();return Ok(());}if byte!=b',' {return Err(error());}frame.state=2;self.position+=1;return Ok(());},
                    _=>{},
                }
            } else {
                if frame.state==0 && byte==b']' {self.close_frame();return Ok(());}
                if frame.state==1 {if byte==b']' {self.close_frame();return Ok(());}if byte!=b',' {return Err(error());}frame.state=2;self.position+=1;return Ok(());}
            }
        }
        let declared_item=self.frames.len().checked_sub(1).filter(|index|matches!(self.frames[*index].state,0|2));
        if let Some(index)=declared_item{if self.frames[index].item_count>=self.limits.maximum_items{return Err(ValueError::new(ValueRefusalKind::WorkLimit,"JSON declared collection extent exceeds caller limit").into());}}
        match byte {
            b'"'=>{self.position+=1;self.lexeme=Some(JsonLexeme::String(JsonStringScan {start:self.position,position:self.position,bytes:0,output:Vec::new(),pending_scalar:0,pending_width:0,pending_index:0,writing:false,admitted:false}));},
            b'-'|b'0'..=b'9'=>self.lexeme=Some(JsonLexeme::Number(NumberScan::new(self.position))),
            b'{'|b'['=>{
                self.admit_container_depth()?;
                if !json_candidate_slot(&mut self.frames,control,effect,receipt)?{return Ok(());}
                self.frames.push_reserved(JsonFrame {object:byte==b'{',state:0,item_count:0,values:Default::default(),entries:Default::default(),key:None,key_offset:0,index:Default::default(),compare:0,duplicate:None,array:Vec::new(),members:Vec::new(),admitted:false,reverse:0}).unwrap_or_else(|_|unreachable!("original JSON grammar reserved its exact next frame"));self.position+=1;
            },
            b't'|b'f'|b'n'=>{let (text,value)=match byte {b't'=>("true",V::json_bool(true)),b'f'=>("false",V::json_bool(false)),_=>("null",V::json_null())};if !borrowed_read_source::starts_with(input,self.position,text) {return Err(error());}self.position+=text.len();self.pending=Some(value);},
            _=>return Err(error()),
        }
        if let Some(index)=declared_item{self.frames[index].item_count+=1;}
        Ok(())
    }
    fn admit_container_depth(&self)->Result<(),JsonError>{let maximum=self.limits.maximum_depth.min(MAX_DEPTH as usize);if self.frames.len()>=maximum{Err(JsonError::MaxDepthExceeded(maximum as u32))}else{Ok(())}}
    fn close_frame(&mut self) {self.frames.last_mut().unwrap().state=8;self.position+=1;}
    fn materialize_frame(&mut self,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,receipt:&mut RetainedCloneProgress)->Result<(),JsonError> {
        let frame=self.frames.last_mut().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"JSON grammar has no frame to materialize"))?;
        if !frame.index.is_drained() {frame.index.drain(effect,receipt)?;return Ok(());}
        if !frame.admitted {if frame.object {frame.members=effect_vec(control,frame.entries.len(),effect)?;receipt.retained_capacity_bytes=frame.members.capacity()*size_of::<(String,V)>();}else {frame.array=effect_vec(control,frame.values.len(),effect)?;receipt.retained_capacity_bytes=frame.array.capacity()*size_of::<V>();}frame.admitted=true;return Ok(());}
        if frame.object {if let Some(entry)=frame.entries.pop(){frame.members.push(entry);return Ok(());}}else if let Some(value)=frame.values.pop(){frame.array.push(value);return Ok(());}
        if !frame.entries.terminal_is_empty() {release_candidate(&mut frame.entries,effect,receipt)?;return Ok(());}
        if !frame.values.terminal_is_empty() {release_candidate(&mut frame.values,effect,receipt)?;return Ok(());}
        let length=if frame.object {frame.members.len()}else {frame.array.len()};
        if frame.reverse<length/2 {let opposite=length-1-frame.reverse;if frame.object {frame.members.swap(frame.reverse,opposite);}else {frame.array.swap(frame.reverse,opposite);}frame.reverse+=1;return Ok(());}
        let frame=self.frames.pop().unwrap();self.pending=Some(if frame.object {V::json_object(frame.members)}else {V::json_array(frame.array)});Ok(())
    }
}

fn ordinary_string_byte(byte: u8) -> bool {
    matches!(byte, 0x20..=0x7f) && !matches!(byte, b'"' | b'\\')
}

semio_framework_value::artifact_retire_leaf!(Number);

impl semio_framework_value::retirement::RetireOwned for Object {
    type RetirementCursor=<Vec<(String,Value)> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value::retirement::RetireOwned::retirement_seed(self.0)}
    fn retirement_birth_bytes(&self)->Option<usize>{semio_framework_value::retirement::RetireOwned::retirement_birth_bytes(&self.0)}
    fn controlled_retirement_supported()->bool{true}
}

impl<V:JsonParsedValue> semio_framework_value::retirement::RetireOwned for JsonFrame<V> {
    type RetirementCursor=semio_framework_value::retirement_fields_type!(JsonCandidates<V>,JsonCandidates<(String,V)>,MemberIndex,Option<String>,Vec<V>,Vec<(String,V)>);
    fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value::retirement_fields_seed!(self.values,self.entries,self.index,self.key,self.array,self.members)}
    fn controlled_retirement_supported()->bool{V::controlled_retirement_supported()}
}

impl semio_framework_value::retirement::RetireOwned for JsonLexeme {
    type RetirementCursor=<Vec<u8> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(self)->Self::RetirementCursor{use semio_framework_value::retirement::RetireOwned;match self{Self::String(value)=>value.output.retirement_seed(),Self::Number(_)=>Vec::<u8>::new().retirement_seed()}}
    fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<Self::RetirementCursor>())}
    fn controlled_retirement_supported()->bool{true}
}

impl<V:JsonParsedValue> semio_framework_value::retirement::RetireOwned for JsonGrammarCursor<V> {
    type RetirementCursor=semio_framework_value::retirement_fields_type!(JsonCandidates<JsonFrame<V>>,Option<JsonLexeme>,Option<V>,Option<V>,JsonCandidates<V>,Option<V>);
    fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value::retirement_fields_seed!(self.frames,self.lexeme,self.pending,self.result,self.retired,self.obsolete)}
    fn controlled_retirement_supported()->bool{V::controlled_retirement_supported()}
}

struct JsonMemberOrder {pub phase:u8,build:usize,pub(super) end:usize,pub(super) root:usize,pub(super) child:usize,pub(super) offset:usize,continuation:u8}

impl JsonMemberOrder {
    pub(super) fn new(length:usize)->Self {Self {phase:0,build:length/2,end:length,root:0,child:0,offset:0,continuation:1}}
    fn compare(&mut self,entries:&[(String,DslValue)],left:usize,right:usize)->Option<std::cmp::Ordering> {let left=entries[left].0.as_bytes().get(self.offset);let right=entries[right].0.as_bytes().get(self.offset);if left!=right || left.is_none() {self.offset=0;Some(left.cmp(&right))}else {self.offset+=1;None}}
    pub(super) fn step(&mut self,entries:&mut [(String,DslValue)])->bool {
        match self.phase {
            0=>{if self.end<2 {return true;}self.phase=1;},
            1=>{if self.build>0 {self.build-=1;self.root=self.build;self.continuation=1;self.phase=2;}else {self.phase=5;}},
            2=>{self.child=self.root.saturating_mul(2).saturating_add(1);if self.child>=self.end {self.phase=self.continuation;}else {self.offset=0;self.phase=if self.child+1<self.end {3}else {4};}},
            3=>{if let Some(order)=self.compare(entries,self.child+1,self.child) {if order==std::cmp::Ordering::Greater {self.child+=1;}self.phase=4;}},
            4=>{if let Some(order)=self.compare(entries,self.child,self.root) {if order==std::cmp::Ordering::Greater {entries.swap(self.child,self.root);self.root=self.child;self.phase=2;}else {self.phase=self.continuation;}}},
            _=>{if self.end<=1 {return true;}self.end-=1;entries.swap(0,self.end);self.root=0;self.continuation=5;self.phase=2;},
        }
        false
    }
}

#[doc(hidden)]
pub struct JsonProjectionIterator<T> {pub values:std::vec::IntoIter<T>,pub allocation:usize}

impl<T> JsonProjectionIterator<T> {pub(super) fn new(values:Vec<T>)->Self {let allocation=values.capacity().saturating_mul(size_of::<T>());Self {values:values.into_iter(),allocation}}pub(super) fn next(&mut self)->Option<T>{self.values.next()}pub(super) fn len(&self)->usize{self.values.len()}}

/// 📮️ Records the synchronous original reply of a cursor whose inherent `close_step(body,effect)` returns a retirement step.
macro_rules! json_retirement_reply{()=>{
    fn close_into<'reply>(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'reply,semio_framework_value::retirement::RetirementStep,semio_framework_value::OriginalRetirementFailure>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'reply,semio_framework_value::retirement::RetirementStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{
        if effect.invocation().is_none(){return Err(ValueError::invariant("JSON retirement requires its original producer invocation"))}
        Ok(match Self::close_step(self,body,effect){semio_framework_value::retirement::RetirementStep::Failure(error,_)=>reply.complete(Err(error)),step=>reply.complete(Ok(step))})
    }
}}

#[doc(hidden)]
pub struct JsonProjectionIteratorRetirement<T:semio_framework_value::retirement::RetireOwned> {pub values:std::mem::ManuallyDrop<std::vec::IntoIter<T>>,pub remaining:usize,pub released:bool,staged:Option<T>}

impl<T:semio_framework_value::retirement::RetireOwned> semio_framework_value::retirement::RetirementCursor for JsonProjectionIteratorRetirement<T> {
        json_retirement_reply!();
        fn next_demand(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{let capacity_bytes=if self.released||self.empty(){0}else{self.next_child().unwrap().retirement_birth_bytes().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"JSON iterator child has no admitted constructor"))?};Ok(semio_framework_value::RetirementDemand{copy_bytes:if capacity_bytes==0{0}else{size_of::<Option<T>>()+capacity_bytes},capacity_bytes,release_bytes:if !self.released&&self.empty(){self.remaining}else{0},depth:usize::from(!self.released),..Default::default()})}


    fn next_computational_work(&self,_:usize)->Result<u64,semio_framework_value::ValueError>{Ok(u64::from(!self.released))}
    fn terminal_is_empty(&self)->bool{self.released}
    fn next_close_byte_demand(&self)->Option<usize>{Some(if !self.released&&self.empty(){self.remaining}else{0})}
    fn next_birth_bytes(&self,_:usize)->Option<usize>{if self.released||self.empty(){Some(0)}else{self.next_child()?.retirement_birth_bytes()}}
    fn terminal_release_bytes(&self)->Option<usize>{self.released.then_some(size_of::<Self>())}
}

impl<T:semio_framework_value::retirement::RetireOwned> JsonProjectionIteratorRetirement<T> {
    fn next_child(&self)->Option<&T>{self.staged.as_ref().or_else(||self.values.as_slice().last())}
    fn empty(&self)->bool{self.staged.is_none()&&self.values.len()==0}
    fn close_step(&mut self,_body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::retirement::RetirementStep {
        use semio_framework_value::retirement::{record_retirement_work,RetirementStep};let grant=effect.grant();
        if self.released{return RetirementStep::Complete(0);}
        if grant.maximum_items==0||effect.maximum_work_units()==0||self.empty()&&self.remaining>grant.maximum_release_bytes{return RetirementStep::BudgetExhausted;}
        if self.staged.is_none(){self.staged=self.values.next_back();}
        if self.staged.is_some(){let turn=semio_framework_value::retirement::admit_retirement_cursor(&mut self.staged,effect);return match turn.result{Ok(Some((cursor,progress)))=>RetirementStep::ChildProgress(cursor,progress,turn.work),Ok(None)=>RetirementStep::BudgetExhausted,Err(error)=>RetirementStep::Failure(error.into(),turn.work)};}
        let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};
        let bytes=std::mem::take(&mut self.remaining);unsafe{std::mem::ManuallyDrop::drop(&mut self.values)};self.released=true;RetirementStep::Progress(semio_framework_value::RetainedCloneProgress{released_bytes:bytes,..Default::default()},work)
    }
}

impl<T:semio_framework_value::retirement::RetireOwned> Drop for JsonProjectionIteratorRetirement<T> {fn drop(&mut self){assert!(std::thread::panicking()||self.released,"JSON projection backing retired before terminal-empty");}}

impl<T:semio_framework_value::retirement::RetireOwned> semio_framework_value::retirement::RetireOwned for JsonProjectionIterator<T> {
    type RetirementCursor=JsonProjectionIteratorRetirement<T>;
    fn retirement_seed(self)->Self::RetirementCursor{JsonProjectionIteratorRetirement {values:std::mem::ManuallyDrop::new(self.values),remaining:self.allocation,released:false,staged:None}}
    fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<JsonProjectionIteratorRetirement<T>>())}
    fn controlled_retirement_supported()->bool{T::controlled_retirement_supported()}
}

#[doc(hidden)]
pub struct JsonProjectionFrame {pub values:JsonProjectionIterator<Value>,pub entries:JsonProjectionIterator<(String,Value)>,pub array:Vec<DslValue>,pub object:Vec<(String,DslValue)>,pub key:Option<String>,is_object:bool,order:Option<JsonMemberOrder>,pub(super) admitted:bool}

#[doc(hidden)]
pub struct JsonCompletedFrameRetirement {pub frame:std::mem::ManuallyDrop<JsonProjectionFrame>,pub phase:u8}

impl JsonCompletedFrameRetirement {
    pub(super) fn new(frame:JsonProjectionFrame)->Result<Self,(ValueError,JsonProjectionFrame)>{if frame.values.len()!=0||frame.entries.len()!=0||!frame.array.is_empty()||!frame.object.is_empty()||frame.key.is_some(){return Err((ValueError::literal(ValueRefusalKind::InvariantViolated,"completed JSON input frame still owns an untransferred value"),frame));}Ok(Self{frame:std::mem::ManuallyDrop::new(frame),phase:0})}
    #[doc(hidden)] pub fn release_demand(&self)->usize{match self.phase{0=>self.frame.values.allocation,1=>self.frame.entries.allocation,2=>self.frame.array.capacity()*size_of::<DslValue>(),3=>self.frame.object.capacity()*size_of::<(String,DslValue)>(),_=>0}}
}

impl semio_framework_value::retirement::RetirementCursor for JsonCompletedFrameRetirement {
        json_retirement_reply!();
        fn next_demand(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{release_bytes:self.release_demand(),depth:usize::from(!self.terminal_is_empty()),..Default::default()})}


    fn terminal_is_empty(&self)->bool{self.phase==4}
    fn next_computational_work(&self,_:usize)->Result<u64,semio_framework_value::ValueError>{Ok(u64::from(!self.terminal_is_empty()))}
    fn next_close_byte_demand(&self)->Option<usize>{Some(self.release_demand())}
    fn next_birth_bytes(&self,_:usize)->Option<usize>{Some(0)}
    fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
}

impl JsonCompletedFrameRetirement {
    pub fn close_step(&mut self,_body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::retirement::RetirementStep{
        use semio_framework_value::retirement::{record_retirement_work,RetirementStep};let grant=effect.grant();
        if self.phase==4{return RetirementStep::Complete(0);}let bytes=self.release_demand();
        if grant.maximum_items==0||effect.maximum_work_units()==0||bytes>grant.maximum_release_bytes{return RetirementStep::BudgetExhausted;}
        let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};
        match self.phase{0=>drop(std::mem::replace(&mut self.frame.values,JsonProjectionIterator::new(Vec::new()))),1=>drop(std::mem::replace(&mut self.frame.entries,JsonProjectionIterator::new(Vec::new()))),2=>drop(std::mem::take(&mut self.frame.array)),3=>drop(std::mem::take(&mut self.frame.object)),_=>unreachable!()}
        self.phase+=1;RetirementStep::Progress(semio_framework_value::RetainedCloneProgress{released_bytes:bytes,..Default::default()},work)
    }
}

impl Drop for JsonCompletedFrameRetirement {fn drop(&mut self){if self.phase!=4{assert!(std::thread::panicking(),"completed JSON input frame must release its original backing before drop");return;}unsafe{std::mem::ManuallyDrop::drop(&mut self.frame);}}}

impl semio_framework_value::retirement::RetireOwned for JsonCompletedFrameRetirement {
    type RetirementCursor=Self;
    fn retirement_seed(self)->Self::RetirementCursor{self}
    fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
    fn controlled_retirement_supported()->bool{true}
}

pub struct JsonValueProjection {#[doc(hidden)] pub pending:Option<Value>,#[doc(hidden)] pub output:Option<DslValue>,#[doc(hidden)] pub frames:Vec<JsonProjectionFrame>,pub(super) ordered:bool,#[doc(hidden)] pub retirement:Option<JsonCompletedFrameRetirement>,pub(super) normal_step_progress:RetainedCloneProgress}

impl JsonValueProjection {
    pub fn new(value:Value)->Self {Self {pending:Some(value),output:None,frames:Vec::new(),ordered:false,retirement:None,normal_step_progress:Default::default()}}
    pub fn new_ordered(value:Value)->Self {let mut cursor=Self::new(value);cursor.ordered=true;cursor}
    pub fn phase(&self)->&'static str {if self.retirement.is_some(){"project-retire"}else if self.frames.last().is_some_and(|frame|!frame.admitted)||self.pending.as_ref().is_some_and(|value|matches!(value,Value::Array(_)|Value::Object(_))){"project-admit"}else{"project"}}
    pub fn normal_step_progress(&self)->RetainedCloneProgress{self.normal_step_progress}
    pub fn normal_step_demands(&self)->Result<RetirementDemand,ValueError>{
        if let Some(retirement)=&self.retirement{return Ok(RetirementDemand{copy_bytes:if semio_framework_value::retirement::RetirementCursor::terminal_is_empty(retirement){size_of::<u8>()}else{0},release_bytes:retirement.release_demand(),depth:1,..Default::default()});}
        let mut demand=RetirementDemand{depth:self.frames.len()+1,..Default::default()};
        if let Some(frame)=self.frames.last().filter(|frame|!frame.admitted){demand.capacity_bytes=if frame.is_object{frame.entries.len()*size_of::<(String,DslValue)>()}else{frame.values.len()*size_of::<DslValue>()};}
        else if self.frames.capacity()==0&&self.pending.as_ref().is_some_and(|value|matches!(value,Value::Array(_)|Value::Object(_))){demand.capacity_bytes=(MAX_DEPTH as usize+2)*size_of::<JsonProjectionFrame>();}
        Ok(demand)
    }
    pub fn step(&mut self,maximum_units:usize,maximum_bytes:usize,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<DslValue>,ValueError>{
        let grant=effect.grant();self.normal_step_progress=Default::default();if maximum_bytes==0{return Ok(None);}
        for _ in 0..maximum_units{
            let remaining=normal_remaining(grant,self.normal_step_progress)?;let demand=self.normal_step_demands()?;if !normal_permit(demand,remaining,self.normal_step_progress!=RetainedCloneProgress::default())?{break;}
            control.checkpoint()?;let before=control.owned_bytes();control.admit_turn_capacity(remaining.maximum_capacity_bytes)?;
            let mut released_bytes=0;let value=if let Some(retirement)=self.retirement.as_mut(){
                use semio_framework_value::retirement::{RetirementCursor,RetirementStep};
                if retirement.terminal_is_empty(){self.retirement=None;}
                else{match retirement.close_step(remaining.maximum_copy_bytes,&mut effect.nested(remaining)){RetirementStep::Failure(error,_)=>return Err(error.into_parts().0.unwrap_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"JSON projection retirement failed without a primary refusal"))),RetirementStep::Bytes(bytes)=>released_bytes=bytes,RetirementStep::Progress(progress,_)=>released_bytes=progress.released_bytes,RetirementStep::BudgetExhausted=>break,_=>{}}}
                None
            }else{self.advance(1,maximum_bytes,control)?};
            self.normal_step_progress=self.normal_step_progress.checked_add(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:control.owned_bytes()-before,released_bytes})?;normal_remaining(grant,self.normal_step_progress)?;
            if value.is_some(){return Ok(value);}
        }
        Ok(None)
    }
    pub(super) fn advance(&mut self,maximum_units:usize,maximum_bytes:usize,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Option<DslValue>,ValueError> {
        if maximum_bytes==0{return Ok(None);}
        for _ in 0..maximum_units {
            control.checkpoint()?;control.step()?;
            if let Some(frame)=self.frames.last_mut().filter(|frame|!frame.admitted){if frame.is_object{frame.object=control.allocate_vec(frame.entries.len())?;}else{frame.array=control.allocate_vec(frame.values.len())?;}frame.admitted=true;continue;}
            if self.pending.as_ref().is_some_and(|value|matches!(value,Value::Array(_)|Value::Object(_)))&&self.frames.capacity()==0{self.frames=control.allocate_vec(MAX_DEPTH as usize+2)?;continue;}
            if let Some(value)=self.output.take() {if let Some(frame)=self.frames.last_mut() {if frame.is_object {frame.object.push((frame.key.take().unwrap(),value));}else {frame.array.push(value);}}else {return Ok(Some(value));}}
            else if self.pending.is_some() {
                if self.frames.len()>MAX_DEPTH as usize{return Err(ValueError::new(ValueRefusalKind::DepthLimit,"JSON projection exceeds nesting limit"));}
                let value=self.pending.take().unwrap();self.output=match value {
                    Value::Null=>Some(DslValue::Null),Value::Bool(value)=>Some(DslValue::Bool(value)),Value::String(value)=>Some(DslValue::String(value)),
                    Value::Number(value)=>Some(DslValue::Number(match value {Number::UInt(value)=>semio_framework_value::Number::UInt(value),Number::Int(value)=>semio_framework_value::Number::Int(value),Number::Float(value)=>semio_framework_value::Number::Float(value)})),
                    Value::Array(values)=>{self.frames.push(JsonProjectionFrame {values:JsonProjectionIterator::new(values),entries:JsonProjectionIterator::new(Vec::new()),array:Vec::new(),object:Vec::new(),key:None,is_object:false,order:None,admitted:false});None},
                    Value::Object(object)=>{self.frames.push(JsonProjectionFrame {values:JsonProjectionIterator::new(Vec::new()),entries:JsonProjectionIterator::new(object.0),array:Vec::new(),object:Vec::new(),key:None,is_object:true,order:None,admitted:false});None},
                };
            } else if let Some(frame)=self.frames.last_mut() {
                if frame.is_object {if let Some((key,value))=frame.entries.next() {frame.key=Some(key);self.pending=Some(value);continue;}if self.ordered {let order=frame.order.get_or_insert_with(||JsonMemberOrder::new(frame.object.len()));if !order.step(&mut frame.object) {continue;}}}
                else if let Some(value)=frame.values.next() {self.pending=Some(value);continue;}
                let mut frame=self.frames.pop().unwrap();self.output=Some(if frame.is_object {DslValue::Object(std::mem::take(&mut frame.object))}else {DslValue::Array(std::mem::take(&mut frame.array))});self.retirement=Some(match JsonCompletedFrameRetirement::new(frame){Ok(owner)=>owner,Err((error,frame))=>{self.frames.push(frame);return Err(error);}});
            } else {return Ok(None);}
        }
        Ok(None)
    }
}

impl semio_framework_value::retirement::RetireOwned for JsonProjectionFrame {
    type RetirementCursor=semio_framework_value::retirement_fields_type!(JsonProjectionIterator<Value>,JsonProjectionIterator<(String,Value)>,Vec<DslValue>,Vec<(String,DslValue)>,Option<String>);
    fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value::retirement_fields_seed!(self.values,self.entries,self.array,self.object,self.key)}
    fn controlled_retirement_supported()->bool{true}
}

impl semio_framework_value::retirement::RetireOwned for JsonValueProjection {
    type RetirementCursor=semio_framework_value::retirement_fields_type!(Option<Value>,Option<DslValue>,Vec<JsonProjectionFrame>,Option<JsonCompletedFrameRetirement>);
    fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value::retirement_fields_seed!(self.pending,self.output,self.frames,self.retirement)}
    fn controlled_retirement_supported()->bool{true}
}

#[cfg(test)]
#[path="🎟️work/🧪️tests/🦀️.rs"]
mod actual_work_tests;
#[cfg(test)]
#[path="🎟️work/🧪️tests/🧵️string-runs.rs"]
mod string_run_tests;
#[cfg(test)]
#[path = "🎟️work/🧪️tests/🔑️members.rs"]
mod member_custody_tests;

impl JsonGrammarCursor<DslValue> {
    /// 🧭️ Detects a requested direct object path at the opening bracket of its array.
    pub fn selected_number_array_start(&self, source: &[u8], path: &[&str]) -> Option<usize> {
        if self.validated_position != source.len() || self.lexeme.is_some() || self.pending.is_some()
            || self.result.is_some() || self.frames.len() != path.len() || path.is_empty()
            || source.get(self.position) != Some(&b'[')
        {
            return None;
        }
        for (index, member) in path.iter().enumerate() {
            let frame = self.frames.get(index)?;
            if !frame.object || frame.state != 4 || frame.key.as_deref() != Some(*member) {
                return None;
            }
        }
        Some(self.position)
    }

    /// 📩️ Advances past one validated numeric child and leaves its ordered object slot in place.
    pub fn accept_number_array_marker(
        &mut self, source: &[u8], path: &[&str], span: &crate::JsonNumberArraySpan<'_>,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let range = span.range(source).ok_or_else(|| ValueError::invariant("JSON number-array marker changed the enclosing source"))?;
        if self.selected_number_array_start(source, path) != Some(range.start) {
            return Err(ValueError::invariant("JSON number-array marker changed the selected object path"));
        }
        let demand = Self::number_array_marker_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand)
            || effect.remaining_work_units()? == 0 || !effect.performed(1)?
        {
            return Ok(Default::default());
        }
        self.position = range.end;
        self.pending = Some(DslValue::Array(Vec::new()));
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    pub fn number_array_marker_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<usize>() + size_of::<Option<DslValue>>(),
            depth: 4,
            ..Default::default()
        }
    }
}

impl JsonGrammarCursor<DslValue> {
    /// 🏷️ Selects a numeric array and borrows the leading discriminator values already parsed.
    pub fn selected_number_array_tags<const N: usize>(
        &self, source: &[u8], path: &[&str], tags: &[(usize, &str); N],
    ) -> Option<(usize, [Option<&DslValue>; N])> {
        let start = self.selected_number_array_start(source, path)?;
        let discriminators = std::array::from_fn(|index| {
            let (layer, key) = tags[index];
            let (name, value) = self.frames.get(layer)?.entries.get(0)?;
            (name == key).then_some(value)
        });
        Some((start, discriminators))
    }
}
