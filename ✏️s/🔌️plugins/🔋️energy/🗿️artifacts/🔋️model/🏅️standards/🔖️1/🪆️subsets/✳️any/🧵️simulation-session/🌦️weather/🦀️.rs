//! 🌦️ Captured linked EPW bytes remain under original request, decoding and numerical source custody.
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_plugin_actor_host::requests::SharedRequestReceiver;
use semio_plugin_decl_views::tool_run_contract::ToolRunJobPort;
use semio_os_kernel::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving;
use semio_framework_value_native_owned::OriginalReceivingPrimary;
use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl, NativeReceivingEffect, NativeReceivingEffectError, NativeReceivingEffectPhase, NativeReceivingEffectPoll};
use semio_s_artifact_stdio_epw::EpwSnapshot;
use semio_s_artifact_stdio_epw::standards::energyplus::subsets::any::schema::snapshot::EpwRecord;
use semio_framework_dsl_record::{BorrowedDslRecord,FieldValue,RecordValue,receiving::{DslOwnedReceivingField,OwnedFieldReceiving,owned::OwnedAdvanceSelection}};
type HeaderBinding=<EpwSnapshot as DslOwnedReceivingField>::Cursor;
type RowBinding=<EpwRecord as DslOwnedReceivingField>::Cursor;
type RowClose=ControlledRetirement<(Option<FieldValue>,EpwRecord)>;
use semio_s_plugin_energy_engine_site::{WeatherData, WeatherRecord};
use std::mem::{ManuallyDrop, size_of};

struct Owned {
    wire: Option<Vec<u8>>,
    fault: Option<semio_framework::Fault>,
    epw: Option<EpwSnapshot>,
    record:Option<RecordValue>,
    header:Option<FieldValue>,
    rows:Vec<FieldValue>,
    row_source:Option<FieldValue>,
    row:Option<EpwRecord>,
    weather: Option<WeatherData>,
    port: Option<ToolRunJobPort>,
}
semio_framework_value::artifact_retire_struct!(Owned { wire, fault, epw, record, header, rows, row_source, row, weather, port });

pub(super) struct LinkedWeather {
    receiver: Option<SharedRequestReceiver>,
    decoder: Option<OriginalSnapshotRecordReceiving<EpwSnapshot>>,
    header_binding:Option<HeaderBinding>,
    row_binding:Option<RowBinding>,
    row_close:Option<RowClose>,
    owned: ManuallyDrop<Owned>,
    closing: Option<ControlledRetirement<Owned>>,
    phase: u8,
    pub(super) units:u64,
    position: usize,
    hasher: semio_framework_hash::Sha256,
    pub(super) digest: Option<[u8; 32]>,
    closed: bool,
    diagnosis: Option<super::EnergySimulationRunReason>,
}

/// 🔒️ The browser host answers `link-read.target-unavailable` for an artifact that is not open; a native host has no link reader wired.
fn not_open(fault: &semio_framework::Fault) -> bool { &*fault.message == "link-read.target-unavailable" || matches!(&*fault.code.0, "not-wired" | "not_wired") }
fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }
fn metadata<T>() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<T>(), depth: 1, ..Default::default() } }
fn funds(grant: RetainedCloneGrant, demand: RetirementDemand) -> bool { semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) }
fn paid(cx: &mut StepContext<'_>, bytes: usize, born: usize) -> Result<(), OriginalTurnFailure> { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: born, ..Default::default() })?; cx.consume_fuel(1); Ok(()) }

impl LinkedWeather {
    pub(super) fn new(receiver: SharedRequestReceiver, port: ToolRunJobPort) -> Self {
        Self { receiver: Some(receiver), decoder: None, header_binding:None,row_binding:None,row_close:None, owned: ManuallyDrop::new(Owned { wire: None, fault: None, epw: None, record:None,header:None,rows:Vec::new(),row_source:None,row:None, weather: None, port: Some(port) }), closing: None, phase: 0, units:0, position: 0, hasher: semio_framework_hash::Sha256::new(), digest: None, closed: false, diagnosis: None }
    }

    /// 📚️ A built-in source whose canonical pack is already in hand takes the same hashing, decoding and projection stages.
    pub(super) fn captured(wire: Vec<u8>, port: ToolRunJobPort) -> Self {
        Self { receiver: None, decoder: None, header_binding:None,row_binding:None,row_close:None, owned: ManuallyDrop::new(Owned { wire: Some(wire), fault: None, epw: None, record:None,header:None,rows:Vec::new(),row_source:None,row:None, weather: None, port: Some(port) }), closing: None, phase: 1, units:0, position: 0, hasher: semio_framework_hash::Sha256::new(), digest: None, closed: false, diagnosis: None }
    }

    /// 🩺️ The localized reason of a refused source, once it has one.
    pub(super) fn diagnosis(&self) -> Option<super::EnergySimulationRunReason> { self.diagnosis }

    pub(super) fn progress(&self)->(u64,u64){(if self.phase>=2{self.owned.wire.as_ref().map_or(0,|bytes|bytes.len())as u64}else if self.phase==1{self.position as u64}else{0},if self.phase>=6{self.owned.weather.as_ref().map_or(self.position,|weather|weather.records.len())as u64}else{0})}

    pub(super) fn step(&mut self, cx: &mut StepContext<'_>, output: &mut Option<WeatherData>) -> Result<bool, OriginalTurnFailure> {
        let before=cx.retained_progress().copied_items;
        let result=self.step_one(cx,output);
        if result.is_err()&&self.diagnosis.is_none(){self.diagnosis=match self.phase{0=>Some(super::EnergySimulationRunReason::WeatherUnresolved),2..=5|10..=13=>Some(super::EnergySimulationRunReason::WeatherUnreadable),_=>None};}
        self.units=self.units.saturating_add((cx.retained_progress().copied_items-before)as u64);
        result
    }

    fn step_one(&mut self, cx: &mut StepContext<'_>, output: &mut Option<WeatherData>) -> Result<bool, OriginalTurnFailure> {
        if cx.should_yield() || cx.retained_grant().maximum_items == 0 || cx.retained_grant().maximum_depth == 0 { return Ok(false); }
        match self.phase {
            0 => {
                let port = self.owned.port.as_ref().unwrap();
                port.wait();
                if let Some(reply) = self.receiver.as_mut().unwrap().take_original(cx)? {
                    port.wake();
                    match reply { Ok(wire) => self.owned.wire = Some(wire), Err(fault) => { if not_open(&fault) { self.diagnosis = Some(super::EnergySimulationRunReason::WeatherNotOpen); } self.owned.fault = Some(fault); return Err(invalid("the bound weather artifact could not be resolved").into()); } }
                    self.phase = 1;
                } else if !self.receiver.as_ref().unwrap().is_pending() {
                    port.wake();
                    if self.receiver.as_ref().unwrap().is_disconnected() { return Err(invalid("the bound weather request ended without its original artifact").into()); }
                }
            }
            1 => {
                let wire = self.owned.wire.as_ref().unwrap();
                let count = (wire.len()-self.position).min(cx.retained_grant().maximum_copy_bytes).min(4096);
                if count == 0 && self.position < wire.len() { return Ok(false); }
                self.hasher.update(&wire[self.position..self.position+count]);
                self.position += count;
                paid(cx, count, 0)?;
                if self.position == wire.len() { self.digest = Some(std::mem::replace(&mut self.hasher, semio_framework_hash::Sha256::new()).finalize()); self.phase = 2; }
            }
            2 => {
                let wire=self.owned.wire.as_ref().unwrap();
                let decoder=&mut self.decoder;
                receive(cx,metadata::<OriginalSnapshotRecordReceiving<EpwSnapshot>>(),|native,grant| {
                    let Some((candidate,progress))=OriginalSnapshotRecordReceiving::admit(wire,"stdio.epw",Default::default(),native,grant)? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
                    *decoder=Some(candidate);
                    Ok(RetainedCloneStep::Progress(progress))
                })?;
                if self.decoder.is_some() { self.phase=3; }
            }
            3 => {
                let wire=self.owned.wire.as_ref().unwrap();
                let decoder=self.decoder.as_mut().unwrap();
                let demand=decoder.demands(wire,4096)?;
                receive_effect(cx,demand,|native,effect|{let turn=decoder.step(wire,native,4096,effect);RetainedWorkOutcome{result:turn.result.map(RetainedCloneStep::Progress),work:turn.work}})?;
                if decoder.record_is_ready() { self.phase=4; }
            }
            4 => {
                let decoder=self.decoder.as_mut().unwrap();
                let output=&mut self.owned.record;
                receive(cx,metadata::<RecordValue>(),|_,grant|decoder.take_record_into(output,grant).map(RetainedCloneStep::Progress))?;
                if self.owned.record.is_some() { self.phase=10; }
            }
            10 => {
                let demand=metadata::<(HeaderBinding,RecordValue,FieldValue,Vec<FieldValue>)>();
                if !funds(cx.retained_grant(),demand){return Ok(false);}
                let record=self.owned.record.as_mut().unwrap();
                let id=EpwSnapshot::RECORD.fields.iter().find(|field|field.key=="records").ok_or_else(||invalid("EPW record declaration has no weather rows"))?.id;
                let rows=record.fields.get_mut(&id).ok_or_else(||invalid("linked EPW has no declared weather rows"))?;
                if !matches!(rows,FieldValue::List(_)){return Err(invalid("linked EPW weather rows have the wrong shape").into());}
                let FieldValue::List(rows)=std::mem::replace(rows,FieldValue::List(Vec::new()))else{unreachable!()};
                if rows.is_empty(){self.owned.rows=rows;return Err(invalid("linked EPW has no weather records").into());}
                self.owned.rows=rows;
                self.owned.header=Some(FieldValue::Record(self.owned.record.take().unwrap()));
                self.header_binding=Some(Default::default());
                self.phase=11;
                paid(cx,demand.copy_bytes,0)?;
            }
            11 => {
                let binding=self.header_binding.as_mut().unwrap();
                if !binding.is_ready(){advance_binding::<EpwSnapshot,_>(cx,binding,&mut self.owned.header)?;}
                else{let output=&mut self.owned.epw;effected(cx,metadata::<EpwSnapshot>(),|effect|binding.take_into(output,effect),identity)?;if self.owned.epw.is_some(){self.phase=5;}}
            }
            5 => {
                let source=self.owned.epw.as_ref().unwrap();
                if source.data_periods.periods.len()>366 { return Err(invalid("linked EPW declares too many calendar periods").into()); }
                let metadata=semio_s_plugin_energy_epw::weather_metadata(source).map_err(|_|invalid("linked EPW location or calendar is invalid"))?;
                let bytes=metadata.location.len();
                let demand=RetirementDemand { copy_bytes:bytes+size_of::<WeatherData>(), capacity_bytes:bytes, depth:1, ..Default::default() };
                if !funds(cx.retained_grant(),demand) { return Ok(false); }
                let mut location=String::new();
                location.try_reserve_exact(bytes).map_err(|_|invalid("linked weather location storage is unavailable"))?;
                location.push_str(metadata.location);
                self.owned.weather=Some(WeatherData { calendar:metadata.calendar, location, latitude_deg:metadata.latitude_deg, longitude_deg:metadata.longitude_deg, elevation_m:metadata.elevation_m, time_zone_hours:metadata.time_zone_hours, records:Vec::new() });
                paid(cx,demand.copy_bytes,bytes)?;
                self.phase=6;
            }
            6 => {
                let records=self.owned.rows.len();
                let bytes=records.checked_mul(size_of::<WeatherRecord>()).ok_or_else(||invalid("linked weather records exceed their address space"))?;
                if !funds(cx.retained_grant(),RetirementDemand { capacity_bytes:bytes, depth:1, ..Default::default() }) { return Ok(false); }
                self.owned.weather.as_mut().unwrap().records.try_reserve_exact(records).map_err(|_|invalid("linked weather record storage is unavailable"))?;
                paid(cx,0,bytes)?;
                self.position=0;
                self.phase=7;
            }
            7 => {
                if self.position==self.owned.rows.len(){self.phase=8;return Ok(false);}
                let demand=metadata::<(RowBinding,FieldValue)>();
                if !funds(cx.retained_grant(),demand){return Ok(false);}
                self.owned.row_source=Some(std::mem::replace(&mut self.owned.rows[self.position],FieldValue::Absent));
                self.row_binding=Some(Default::default());
                self.phase=12;
                paid(cx,demand.copy_bytes,0)?;
            }
            12 => {
                let binding=self.row_binding.as_mut().unwrap();
                if !binding.is_ready(){advance_binding::<EpwRecord,_>(cx,binding,&mut self.owned.row_source)?;}
                else{let output=&mut self.owned.row;effected(cx,metadata::<EpwRecord>(),|effect|binding.take_into(output,effect),identity)?;if self.owned.row.is_some(){self.phase=13;}}
            }
            13 => {
                let demand=metadata::<(WeatherRecord,RowClose,Option<FieldValue>,EpwRecord)>();
                if !funds(cx.retained_grant(),demand){return Ok(false);}
                let record=semio_s_plugin_energy_epw::weather_record(self.owned.row.as_ref().unwrap()).map_err(|_|invalid("linked EPW contains an invalid hourly weather record"))?;
                self.owned.weather.as_mut().unwrap().records.push(record);
                let original=self.owned.row.take().unwrap();
                match ControlledRetirement::new((self.owned.row_source.take(),original)){Ok(close)=>self.row_close=Some(close),Err((error,(source,row)))=>{self.owned.row_source=source;self.owned.row=Some(row);return Err(error.into());}}
                self.phase=14;
                paid(cx,demand.copy_bytes,0)?;
            }
            14 => {
                let binding=self.row_binding.as_mut().unwrap();
                if !binding.terminal_is_empty(){let demand=binding.close_demands(4096)?;effected(cx,demand,|effect|binding.close_step(effect),OriginalRetirementFailure::into_value_error)?;}
                else{let demand=metadata::<Option<RowBinding>>();if funds(cx.retained_grant(),demand){self.row_binding=None;self.phase=15;paid(cx,demand.copy_bytes,0)?;}}
            }
            15 => {
                let close=self.row_close.as_mut().unwrap();
                if !close.terminal_is_empty(){let demand=close.selected_demand(4096)?;effected(cx,demand,|effect|close.step(4096,effect).map(|step|step.progress()),OriginalRetirementFailure::into_value_error)?;}
                else{let demand=metadata::<Option<RowClose>>();if funds(cx.retained_grant(),demand){self.row_close=None;self.position+=1;self.phase=7;paid(cx,demand.copy_bytes,0)?;}}
            }
            8 => {
                let demand=metadata::<Option<WeatherData>>();
                if output.is_some() { return Err(invalid("linked weather recipient is already occupied").into()); }
                if !funds(cx.retained_grant(),demand) { return Ok(false); }
                *output=self.owned.weather.take();
                self.phase=9;
                paid(cx,demand.copy_bytes,0)?;
                return Ok(true);
            }
            _ => return Ok(true),
        }
        Ok(false)
    }

    pub(super) fn close_demands(&self) -> Result<RetirementDemand,ValueError> {
        if let Some(receiver)=self.receiver.as_ref() { return if receiver.terminal_is_empty(){Ok(metadata::<Option<SharedRequestReceiver>>())}else{receiver.close_demands(4096)}; }
        if let Some(binding)=self.row_binding.as_ref(){return if binding.terminal_is_empty(){Ok(metadata::<Option<RowBinding>>())}else{binding.close_demands(4096)};}
        if let Some(binding)=self.header_binding.as_ref(){return if binding.terminal_is_empty(){Ok(metadata::<Option<HeaderBinding>>())}else{binding.close_demands(4096)};}
        if let Some(close)=self.row_close.as_ref(){return if close.terminal_is_empty(){Ok(metadata::<Option<RowClose>>())}else{close.selected_demand(4096)};}
        if let Some(decoder)=self.decoder.as_ref() { return if decoder.terminal_is_empty(){Ok(metadata::<Option<OriginalSnapshotRecordReceiving<EpwSnapshot>>>())}else{decoder.close_demands(4096)}; }
        if let Some(close)=self.closing.as_ref() { return if close.terminal_is_empty(){Ok(metadata::<Option<ControlledRetirement<Owned>>>())}else{close.selected_demand(4096)}; }
        if !self.closed { return Ok(RetirementDemand { copy_bytes:2*size_of::<ControlledRetirement<Owned>>()+size_of::<Owned>(),depth:1,..Default::default() }); }
        Ok(Default::default())
    }

    pub(super) fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<RetainedCloneProgress,OriginalTurnFailure> {
        let demand=self.close_demands()?;
        let before=cx.retained_progress();
        crate::sim_retirement::energy_effect_step(cx,demand,|effect|{
            if let Some(receiver)=self.receiver.as_mut() { if !receiver.terminal_is_empty(){return receiver.close_step(effect);}self.receiver=None; }
            else if let Some(binding)=self.row_binding.as_mut(){if !binding.terminal_is_empty(){return crate::settled_step(binding.close_step(effect).map(RetainedCloneStep::Progress));}self.row_binding=None;}
            else if let Some(binding)=self.header_binding.as_mut(){if !binding.terminal_is_empty(){return crate::settled_step(binding.close_step(effect).map(RetainedCloneStep::Progress));}self.header_binding=None;}
            else if let Some(close)=self.row_close.as_mut(){if !close.terminal_is_empty(){return crate::settled_step(close.step(4096,effect));}self.row_close=None;}
            else if let Some(decoder)=self.decoder.as_mut() { if !decoder.terminal_is_empty(){return crate::settled_step(decoder.close_poll(4096,effect));}self.decoder=None; }
            else if let Some(close)=self.closing.as_mut() { if !close.terminal_is_empty(){return crate::settled_step(close.step(4096,effect));}self.closing=None;self.closed=true; }
            else if !self.closed { let original=std::mem::replace(&mut *self.owned,Owned { wire:None,fault:None,epw:None,record:None,header:None,rows:Vec::new(),row_source:None,row:None,weather:None,port:None });match ControlledRetirement::new(original){Ok(close)=>self.closing=Some(close),Err((error,original))=>{*self.owned=original;return Err(error);}} }
            crate::effect_move(effect,RetainedCloneProgress { copied_items:1,copied_bytes:demand.copy_bytes,..Default::default() })
        })?;
        let after=cx.retained_progress();
        Ok(RetainedCloneProgress { copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes })
    }

    pub(super) fn register_close_wake(&self,wake:&std::task::Waker)->bool { self.receiver.as_ref().is_some_and(|receiver|receiver.register_wake(wake)) }
    pub(super) fn terminal_is_empty(&self)->bool { self.closed&&self.receiver.is_none()&&self.decoder.is_none()&&self.header_binding.is_none()&&self.row_binding.is_none()&&self.row_close.is_none()&&self.closing.is_none() }
}
impl Drop for LinkedWeather { fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"linked weather requires original source closure");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.owned)}}} }

fn receiving_fault<E:NativeReceivingEffectError>(error:E)->ValueError{let progress=error.receiving_progress();error.cause().cloned().unwrap_or_else(||ValueError::invariant("native receiving failed without a typed cause")).with_retained_progress(progress)}
fn receive(cx:&mut StepContext<'_>,demand:RetirementDemand,run:impl FnOnce(&mut NativeDecodeControl<'_>,RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>)->Result<RetainedCloneProgress,OriginalTurnFailure>{
 if cx.should_yield()||!funds(cx.retained_grant(),demand){return Ok(Default::default())}
 let mut out=None;let mut done=None;
 cx.with_native_receiving(&mut out,|native,grant|{done=Some(run(native,grant));Ok(())})?;
 let Some(result)=done else{return Ok(Default::default())};
 let progress=match &result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
 semio_framework_job::receive_original_receiving_work(cx,RetainedWorkOutcome{result,work:u128::from(progress!=RetainedCloneProgress::default())})?;
 Ok(progress)
}
fn receive_progress(cx:&mut StepContext<'_>,demand:RetirementDemand,run:impl FnOnce(&mut NativeDecodeControl<'_>,u64,RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>)->Result<(),OriginalTurnFailure>{
 if cx.should_yield()||!funds(cx.retained_grant(),demand){return Ok(())}
 let maximum=cx.fuel_remaining();let mut out=None;let mut polled=None;
 cx.with_native_receiving(&mut out,|native,grant|{polled=Some(run(native,maximum,grant));Ok(())})?;
 match polled{Some(RetainedWorkPoll::Complete(turn))=>{semio_framework_job::receive_original_receiving_work(cx,RetainedWorkOutcome{result:turn.result.map(RetainedCloneStep::Progress).map_err(primary),work:turn.work})?;Ok(())},Some(RetainedWorkPoll::Pending{work})=>{cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));Ok(())},None=>Ok(())}
}
fn receive_effect<E:NativeReceivingEffectError>(cx:&mut StepContext<'_>,demand:RetirementDemand,run:impl FnOnce(&mut NativeDecodeControl<'_>,&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,E>)->Result<(),OriginalTurnFailure>{
 if cx.should_yield()||!funds(cx.retained_grant(),demand){return Ok(())}
 let maximum=cx.fuel_remaining();let mut out=None;let mut frame=NativeReceivingEffect::<E>::default();let mut done=None;
 cx.with_native_receiving(&mut out,|native,_|{let polled=native.receive_effect(demand,maximum,&mut frame,run)?;if matches!(polled,NativeReceivingEffectPoll::Pending{work:0})&&frame.phase()==NativeReceivingEffectPhase::Granted{frame.cancel_unstarted(native)?}done=Some(polled);Ok(())})?;
 match done{Some(NativeReceivingEffectPoll::Complete(turn))=>{semio_framework_job::receive_original_receiving_work(cx,RetainedWorkOutcome{result:turn.result.map_err(receiving_fault),work:turn.work})?;Ok(())},Some(NativeReceivingEffectPoll::Pending{work:0})|None=>Ok(()),Some(NativeReceivingEffectPoll::Pending{..})=>Err(ValueError::invariant("original weather receiving suspended past its turn").into())}
}
fn effected<E>(cx:&mut StepContext<'_>,demand:RetirementDemand,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneProgress,E>,fault:fn(E)->ValueError)->Result<RetainedCloneProgress,OriginalTurnFailure>{
 let grant=cx.retained_grant();if cx.should_yield()||!funds(grant,demand){return Ok(Default::default())}
 let Some((poll,performed))=cx.with_original_effect(grant,|_,effect|run(effect))?else{return Ok(Default::default())};
 cx.consume_work(performed);
 match poll{RetainedWorkPoll::Pending{..}=>Ok(Default::default()),RetainedWorkPoll::Complete(turn)=>match turn.result{Ok(progress)=>{cx.consume_retained(progress)?;Ok(progress)},Err(error)=>Err(fault(error).into())}}
}
fn advance_binding<T:RetireOwned,B:OwnedFieldReceiving<T>>(cx:&mut StepContext<'_>,binding:&mut B,source:&mut Option<FieldValue>)->Result<(),OriginalTurnFailure>{
 let demand=binding.demands(source,4096)?;
 match binding.select_advance(source,4096,cx.fuel_remaining())?{
  OwnedAdvanceSelection::Local{..}=>{effected(cx,demand,|effect|binding.advance_local(source,4096,effect),primary)?;},
  OwnedAdvanceSelection::Nested{..}=>receive_progress(cx,demand,|native,maximum,grant|match native.source_witness(){Ok(witness)=>binding.advance_nested(source,native,witness,4096,maximum,grant),Err(error)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})})?,
 }
 Ok(())
}

#[cfg(test)]
#[path="🧪️.rs"]
mod tests;
fn identity(error:ValueError)->ValueError{error}
fn primary(p:OriginalReceivingPrimary)->ValueError{let progress=p.progress;p.primary.or(p.quote_refusal).or(p.allocation_refusal).unwrap_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"the linked weather receiver lost its refusal")).with_retained_progress(progress)}
