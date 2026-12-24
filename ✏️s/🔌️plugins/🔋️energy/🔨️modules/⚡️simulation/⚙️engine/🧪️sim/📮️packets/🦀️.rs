//! 📮️ Job authority wire surface: packet leases for preview, checkpoint, commit and fault, result hand-off, weather and wire building, and the numerical digest.

use super::*;
use crate::site::{design_day_hour, synthetic_hour};

impl EnergyJobAuthority {
    pub fn stage(&self) -> EnergyJobStage {
        self.stage
    }

    pub fn cursor(&self) -> EnergyJobCursor {
        EnergyJobCursor {
            input_identity_bytes: self.input_identity.processed_bytes(),
            input_identity_ready: self.input_identity.digest().is_some(),
            stage: self.stage,
            tier: self.tier,
            warmup_hour: self.warmup_hour,
            warmup_hours: self.config.warmup_days.saturating_mul(24),
            timestep: self.hour_index,
            total_timesteps: self.total_timesteps,
            facility_electricity_kwh: self.facility_electricity_j / 3_600_000.0,
        }
    }

    pub fn preview(&self) -> Option<&EnergyJobPreview> {
        self.publication.preview.as_ref().and_then(EnergyWirePacket::preview)
    }

    pub fn take_preview_packet(&mut self, generation: Generation) -> Result<Option<EnergyWirePacket>, EnergyWireRejection> {
        if generation != self.operation.generation {
            return Err(EnergyWireRejection::Identity);
        }
        Ok(self.publication.preview.take())
    }

    #[expect(clippy::result_large_err, reason = "Returns the exact rejected packet, lease, model, or job owner for retry and bounded retirement without allocating on refusal.")]
    pub fn retry_preview_packet(&mut self, packet: EnergyWirePacket) -> Result<(), EnergyWirePacket> {
        if !self.packet_matches(&packet, EnergyWireKind::Preview) || self.publication.preview.is_some() || self.publication.retiring_preview.is_some() {
            return Err(packet);
        }
        self.publication.preview = Some(packet);
        Ok(())
    }

    pub fn take_checkpoint_packet(&mut self, generation: Generation) -> Result<Option<EnergyWireLease>, EnergyWireRejection> {
        if generation != self.operation.generation {
            return Err(EnergyWireRejection::Identity);
        }
        Ok(self.publication.checkpoints.take())
    }

    #[expect(clippy::result_large_err, reason = "Returns the exact rejected packet, lease, model, or job owner for retry and bounded retirement without allocating on refusal.")]
    pub fn retry_checkpoint_packet(&mut self, lease: EnergyWireLease) -> Result<(), EnergyWireLease> {
        self.publication.checkpoints.retry(lease)
    }

    #[expect(clippy::result_large_err, reason = "Returns the exact rejected packet, lease, model, or job owner for retry and bounded retirement without allocating on refusal.")]
    pub fn ack_checkpoint_packet(&mut self, lease: EnergyWireLease) -> Result<(), EnergyWireLease> {
        self.publication.checkpoints.ack(lease)
    }

    #[expect(clippy::result_large_err, reason = "Returns the exact rejected packet, lease, model, or job owner for retry and bounded retirement without allocating on refusal.")]
    pub fn ack_checkpoint_for_restore(&mut self, lease: EnergyWireLease) -> Result<EnergyWirePacket, EnergyWireLease> {
        self.publication.checkpoints.ack_transfer(lease)
    }

    pub fn take_commit_packet(&mut self, generation: Generation) -> Result<Option<EnergyWireLease>, EnergyWireRejection> {
        if generation != self.operation.generation {
            return Err(EnergyWireRejection::Identity);
        }
        Ok(self.publication.commits.take())
    }

    #[expect(clippy::result_large_err, reason = "Returns the exact rejected packet, lease, model, or job owner for retry and bounded retirement without allocating on refusal.")]
    pub fn retry_commit_packet(&mut self, lease: EnergyWireLease) -> Result<(), EnergyWireLease> {
        self.publication.commits.retry(lease)
    }

    #[expect(clippy::result_large_err, reason = "Returns the exact rejected packet, lease, model, or job owner for retry and bounded retirement without allocating on refusal.")]
    pub fn ack_commit_packet(&mut self, lease: EnergyWireLease) -> Result<(), EnergyWireLease> {
        match self.publication.commits.ack(lease) {
            Ok(()) => {
                self.commit_acknowledged = true;
                Ok(())
            }
            Err(lease) => Err(lease),
        }
    }

    pub fn take_fault_packet(&mut self, generation: Generation) -> Result<Option<EnergyWireLease>, EnergyWireRejection> {
        if generation != self.operation.generation {
            return Err(EnergyWireRejection::Identity);
        }
        Ok(self.publication.faults.take())
    }

    #[expect(clippy::result_large_err, reason = "Returns the exact rejected packet, lease, model, or job owner for retry and bounded retirement without allocating on refusal.")]
    pub fn retry_fault_packet(&mut self, lease: EnergyWireLease) -> Result<(), EnergyWireLease> {
        self.publication.faults.retry(lease)
    }

    #[expect(clippy::result_large_err, reason = "Returns the exact rejected packet, lease, model, or job owner for retry and bounded retirement without allocating on refusal.")]
    pub fn ack_fault_packet(&mut self, lease: EnergyWireLease) -> Result<(), EnergyWireLease> {
        self.publication.faults.ack(lease)
    }

    fn packet_matches(&self, packet: &EnergyWirePacket, kind: EnergyWireKind) -> bool {
        packet.kind == kind
            && packet.identity.operation == self.operation.operation.0
            && packet.identity.base_revision == self.operation.base_revision.0
            && packet.identity.generation == self.operation.generation.0
            && packet.identity.seed == self.operation.seed
    }

    pub fn take_results(&mut self) -> Option<Results> {
        self.result.take()
    }

    /// 📈️ Borrows the original hourly table before and after final result assembly.
    pub fn live_time_series(&self) -> &TimeSeriesTable {
        self.result.as_ref().map_or(&self.time_series, |results| &results.time_series)
    }

    /// 🧱️ The live per-surface energy table WHILE the run is running — the only path to per-surface
    /// physics before the job settles, since the framework tool-run driver discards the settled
    /// `Complete` candidate's payload unread. A run job reads this on a tier boundary and encodes it
    /// into its tick payload (`ToolRunView::payload`). `None` before the state is initialized.
    pub fn per_surface_energy(&self) -> Option<&results::SurfaceEnergyTable> {
        self.state.as_ref().map(|state| &state.per_surface)
    }

    /// 📒️ The byte image of the run's published figures, from the start of the run period on.
    pub fn ledger_bytes(&self) -> Option<&[u8]> {
        match self.result.as_ref() {
            Some(results) => Some(results.ledger.as_slice()).filter(|ledger| !ledger.is_empty()),
            None => self.ledger.as_ref().filter(|ledger| ledger.hours_filled() > 0).map(crate::results::ledger::Ledger::bytes),
        }
    }

    /// 🕐️ The run hours the ledger has closed.
    pub fn ledger_hours(&self) -> usize {
        self.ledger_bytes().and_then(|image| image.get(12..16)).map_or(0, |word| u32::from_le_bytes(word.try_into().unwrap_or_default()) as usize)
    }

    pub(super) fn set_stage(&mut self, context: &mut StepContext<'_>, stage: EnergyJobStage) {
        self.stage = stage;
        context.set_stage(stage.label());
    }

    /// 🌦️ Weather-table index of the first hour of the run period.
    pub(super) fn weather_calendar(&self)->crate::site::WeatherCalendar{self.config.weather.as_ref().map_or(crate::site::WeatherCalendar::ActualDates,|weather|weather.calendar)}

    /// 🔎️ Exact authored calendar matching over the admitted timestamp sequence.
    pub(super) fn weather_index(&self,date:crate::calendar::SimDate,hour:u8)->Option<usize>{crate::site::chronology::record_index(self.weather_calendar(),self.weather_cursor,|i|(i<self.weather_cursor).then(||self.weather_record(i)),date,hour)}

    /// 🌦️ The run starts at its authored first date, independent of weather-file length.
    pub(super) fn run_start_record(&self)->Option<usize>{let period=SimulationKernel::run_period(&self.config);self.weather_index(calendar::SimDate::new(period.year,period.start_month,period.start_day),0)}

    /// 🌗️ Continuous simulation keeps real neighbour timestamps; warmup explicitly repeats its selected day.
    pub(super) fn hour_weather(&self,index:usize,repeat_day:bool)->Option<HourWeather>{let[previous,current,next]=crate::site::chronology::neighbours(self.weather_cursor,|i|(i<self.weather_cursor).then(||self.weather_record(i)),index,if repeat_day{crate::site::chronology::NeighbourPolicy::RepeatDay}else{crate::site::chronology::NeighbourPolicy::Continuous})?;Some(HourWeather{previous,current,next})}

    pub(super) fn weather_record(&self,index:usize)->WeatherRecord{
        if let Some(weather)=&self.config.weather{return weather.records[index];}
        let mut record=match self.config.environment{SimulationEnvironment::HeatingDesignDay=>design_day_hour((index%24)as u32,-10.0),SimulationEnvironment::CoolingDesignDay=>design_day_hour((index%24)as u32,35.0),SimulationEnvironment::WeatherRunPeriod|SimulationEnvironment::CustomDesignPeriod=>synthetic_hour(index as u32)};
        let period=SimulationKernel::run_period(&self.config);let date=crate::site::chronology::date_after_days(calendar::SimDate::new(period.year,period.start_month,period.start_day),(index/24)as u32).expect("validated bounded synthetic calendar");record.year=date.year;record.month=date.month;record.day=date.day;record
    }

    /// 🌦️ The hour at `index` with its neighbours the way an hourly weather file is interpolated:
    /// the previous hour (the day's last hour when the run or the warmup day starts), the current
    /// hour, and the next hour of the same day (the day's first hour after its last).
    pub fn step_input_identity(&mut self, context: &mut StepContext<'_>) -> Result<bool, EnergyWireRejection> {
        if self.input_identity.digest().is_some() { return Ok(true); }
        let progress = match self.input_identity.advance(&self.model, &self.config, context.retained_grant()) {
            Ok(progress) => progress,
            Err(error) => { let _ = context.consume_retained(error.retained_progress()); return Err(EnergyWireRejection::Backing); }
        };
        context.consume_retained(progress).map_err(|_| EnergyWireRejection::Backing)?;
        Ok(self.input_identity.digest().is_some())
    }

    

    pub fn wire_identity(&self, sequence: u64) -> EnergyWireIdentity {
        EnergyWireIdentity { operation: self.operation.operation.0, base_revision: self.operation.base_revision.0, generation: self.operation.generation.0, seed: self.operation.seed, sequence }
    }

    pub fn start_wire(&mut self, kind: EnergyWireKind, sequence: u64, stream: JobPayloadStream) -> Result<(), EnergyWireRejection> {
        if self.numerical_census.operations != 1 || self.numerical_census.process_jobs != 1 {
            return Err(EnergyWireRejection::Operations);
        }
        if self.numerical_census.pages == 0 || self.numerical_census.observed_items == 0 {
            return Err(EnergyWireRejection::Pages);
        }
        if self.wire_build.is_some() || self.wire_ready.is_some() || self.commit_reservation.is_some() || self.builder_retiring.is_some() {
            return Err(EnergyWireRejection::Saturated);
        }
        if kind == EnergyWireKind::Checkpoint && self.input_identity.digest().is_none() { return Err(EnergyWireRejection::Identity); }
        self.wire_build = Some(EnergyWireBuild { kind, identity: self.wire_identity(sequence), stream, builder: None, field: 0 });
        Ok(())
    }

    fn wire_fragment(&self, kind: EnergyWireKind, field: u8) -> Option<([u8; ENERGY_WIRE_HEADER_BYTES], usize)> {
        let mut bytes = [0; ENERGY_WIRE_HEADER_BYTES];
        let length = match field {
            0 => {
                bytes = energy_wire_header(kind, self.wire_identity(self.wire_build.as_ref()?.identity.sequence), self.numerical_census, self.stage, self.tier);
                ENERGY_WIRE_HEADER_BYTES
            }
            1 => {
                bytes[..4].copy_from_slice(&self.warmup_hour.to_le_bytes());
                bytes[4..8].copy_from_slice(&self.hour_index.to_le_bytes());
                bytes[8..12].copy_from_slice(&self.total_timesteps.to_le_bytes());
                if kind == EnergyWireKind::Preview {
                    bytes[12..20].copy_from_slice(&(self.facility_electricity_j / 3_600_000.0).to_le_bytes());
                    20
                } else {
                    12
                }
            }
            2 if kind == EnergyWireKind::Checkpoint => {
                bytes[..8].copy_from_slice(&self.rng_state.to_le_bytes());
                bytes[8..16].copy_from_slice(&(self.weather_cursor as u64).to_le_bytes());
                bytes[16..24].copy_from_slice(&(self.weather_target as u64).to_le_bytes());
                24
            }
            3 if kind == EnergyWireKind::Checkpoint => {
                bytes[..8].copy_from_slice(&(self.aggregate_zone_cursor as u64).to_le_bytes());
                bytes[12..16].copy_from_slice(&(self.ledger_cursor as u32).to_le_bytes());
                bytes[9] = self.initialize_backing_stage;
                bytes[10] = self.run_backing_stage;
                bytes[11] = u8::from(self.checkpoint_due);
                bytes[16..24].copy_from_slice(&(self.time_series.series.len() as u64).to_le_bytes());
                bytes[24..32].copy_from_slice(&(self.ledger_hours() as u64).to_le_bytes());
                bytes[32..40].copy_from_slice(&(self.zone_temperature_history.len() as u64).to_le_bytes());
                bytes[40..48].copy_from_slice(&self.numerical_digest().to_le_bytes());
                48
            }
            4 if kind == EnergyWireKind::Checkpoint => {
                bytes[..32].copy_from_slice(self.input_identity.digest()?);
                32
            }
            _ => return None,
        };
        Some((bytes, length))
    }

    pub fn step_wire_build(&mut self, context: &mut StepContext<'_>) -> Result<bool, EnergyWireRejection> {
        if context.should_yield() { return Ok(false); }
        let (kind, field) = self.wire_build.as_ref().map(|build| (build.kind, build.field)).ok_or(EnergyWireRejection::Backing)?;
        let fragment = self.wire_fragment(kind, field);
        let build = self.wire_build.as_mut().ok_or(EnergyWireRejection::Backing)?;
        let backing = |_: ()| EnergyWireRejection::Backing;
        if build.builder.is_none() {
            let turn = semio_framework_job_payload::RetainedPayloadBuilder::admit_boxed(build.stream, &mut build.builder, &*context);
            energy_post(context, turn).map_err(backing)?;
            return Ok(false);
        }
        let builder = build.builder.as_mut().ok_or(EnergyWireRejection::Backing)?;
        if !builder.is_initialized() {
            let turn = builder.advance_initialization(&*context);
            energy_post(context, turn).map_err(backing)?;
            return Ok(false);
        }
        let Some((fragment, length)) = fragment else {
            context.consume_fuel(1);
            if builder.staged_page_len().is_some() {
                let turn = builder.commit_staged_page_funded(context);
                energy_post(context, turn).map_err(backing)?;
                return Ok(false);
            }
            if builder.published().is_none() {
                let turn = builder.seal(&*context);
                energy_post(context, turn).map_err(backing)?;
                return Ok(false);
            }
            let mut payload = None;
            let turn = builder.take_finished(&mut payload, context.retained_grant());
            energy_post(context, turn).map_err(backing)?;
            let Some(payload) = payload else { return Ok(false) };
            let build = self.wire_build.take().ok_or(EnergyWireRejection::Backing)?;
            self.builder_retiring = build.builder;
            self.wire_ready = Some(EnergyWirePacket { kind: build.kind, identity: build.identity, payload, preview: None, reservation: None });
            return Ok(true);
        };
        if builder.staged_page_len().is_none() {
            let turn = builder.begin_staged_page_funded(context);
            energy_post(context, turn).map_err(backing)?;
            return Ok(false);
        }
        context.consume_fuel(1);
        if builder.staged_page_remaining() < length {
            let turn = builder.commit_staged_page_funded(context);
            energy_post(context, turn).map_err(backing)?;
            return Ok(false);
        }
        let turn = builder.write_staged_source_funded(context, &fragment[..length]);
        if energy_post(context, turn).map_err(backing)? {
            build.field = build.field.checked_add(1).ok_or(EnergyWireRejection::Items)?;
        }
        Ok(false)
    }

    pub(super) fn begin_preview(&mut self, context: &mut StepContext<'_>) -> EnergyRun {
        let sequence = match context.next_preview_sequence() {
            Ok(sequence) => sequence,
            Err(_) => return EnergyRun::Fault,
        };
        if self.start_wire(EnergyWireKind::Preview, sequence, JobPayloadStream::Preview).is_err() {
            return EnergyRun::Yield;
        }
        EnergyRun::Yield
    }

    pub(super) fn drive_wire_publication(&mut self, context: &mut StepContext<'_>) -> Option<EnergyRun> {
        if self.builder_retiring.is_some() {
            context.consume_fuel(1);
            let demand = match self.builder_retiring.as_deref().map(energy_builder_demand) { Some(Ok(demand)) => demand, _ => return Some(Self::fault()) };
            let builder = &mut self.builder_retiring;
            return match crate::retirement::energy_effect_step(context, demand, |effect| energy_builder_close(builder, effect)) {
                Ok(_) => Some(EnergyRun::Yield),
                Err(_) => Some(Self::fault()),
            };
        }
        if let Some(retiring) = self.publication.retiring_preview.as_mut() {
            context.consume_fuel(1);
            let demand = match retiring.retirement_demands() { Ok(demand) => demand, Err(_) => return Some(Self::fault()) };
            match crate::retirement::energy_effect_step(context, demand, |effect| retiring.close_step(effect)) {
                Ok(_) => { if retiring.terminal_is_empty() { self.publication.retiring_preview = None; } return Some(EnergyRun::Yield); },
                Err(_) => return Some(Self::fault()),
            }
        }
        if self.wire_build.is_some() {
            if self.step_wire_build(context).is_err() {
                return Some(Self::fault());
            }
            return Some(EnergyRun::Yield);
        }
        let mut packet = self.wire_ready.take()?;
        context.consume_fuel(1);
        match packet.kind {
            EnergyWireKind::Preview => {
                if self.publication.preview.is_some() {
                    self.publication.retiring_preview = self.publication.preview.take();
                    self.wire_ready = Some(packet);
                    return Some(EnergyRun::Yield);
                }
                let Some(preview) = decode_preview_packet(&packet) else {
                    self.wire_ready = Some(packet);
                    return Some(Self::fault());
                };
                packet.preview = Some(preview);
                self.publication.preview = Some(packet);
                Some(EnergyRun::Preview)
            }
            EnergyWireKind::Checkpoint => match self.publication.checkpoints.push(packet) {
                Ok(()) => Some(EnergyRun::Checkpoint(self.hour_index as u64)),
                Err(packet) => {
                    self.wire_ready = Some(packet);
                    Some(EnergyRun::Yield)
                }
            },
            EnergyWireKind::Commit => match self.publication.commits.push(packet) {
                Ok(()) => {
                    self.stage = EnergyJobStage::Complete;
                    Some(EnergyRun::Yield)
                }
                Err(packet) => {
                    self.wire_ready = Some(packet);
                    Some(EnergyRun::Yield)
                }
            },
            EnergyWireKind::Fault => match self.publication.faults.push(packet) {
                Ok(()) => Some(Self::fault()),
                Err(packet) => {
                    self.wire_ready = Some(packet);
                    Some(EnergyRun::Yield)
                }
            },
        }
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn numerical_cursor_signature(&self) -> [u64; 13] {
        [
            self.stage.code() as u64,
            self.tier.code() as u64,
            self.weather_cursor as u64,
            self.weather_target as u64,
            self.initialize_cursor as u64,
            self.warmup_hour as u64,
            self.hour_index as u64,
            self.aggregate_zone_cursor as u64,
            self.ledger_cursor as u64,
            self.encode_section as u64,
            self.encode_record_cursor as u64,
            self.encode_sample_cursor as u64,
            self.encode_name_cursor as u64,
        ]
    }

    pub fn numerical_digest(&self) -> u64 {
        let mut digest = 0xcbf2_9ce4_8422_2325u64;
        for value in [
            self.stage.code() as u64,
            self.tier.code() as u64,
            self.rng_state,
            self.weather_cursor as u64,
            self.weather_target as u64,
            self.initialize_cursor as u64,
            self.initialize_backing_stage as u64,
            self.warmup_hour as u64,
            self.total_timesteps as u64,
            self.run_backing_stage as u64,
            self.hour_index as u64,
            self.aggregate_zone_cursor as u64,
            self.ledger_cursor as u64,
            self.facility_electricity_j.to_bits(),
            self.time_series.series.len() as u64,
            self.ledger_hours() as u64,
            self.zone_temperature_history.len() as u64,
            self.previous_temperatures.len() as u64,
            self.previous_loads.len() as u64,
            self.state.as_ref().map_or(0, |state| state.zones.len()) as u64,
            self.state.as_ref().map_or(0, |state| state.surfaces.len()) as u64,
            self.validation.stage as u64,
            self.precompute.is_some() as u64,
            self.pre.is_some() as u64,
            self.timestep_builder.is_some() as u64,
            self.timestep_work.is_some() as u64,
            self.aggregate_zone_work.is_some() as u64,
            self.checkpoint_due as u64,
        ] {
            digest ^= value;
            digest = digest.wrapping_mul(0x100_0000_01b3);
        }
        if let Some(builder) = self.precompute.as_ref() {
            for value in builder.retained_wire_signature() {
                digest ^= value;
                digest = digest.wrapping_mul(0x100_0000_01b3);
            }
        }
        if let Some(builder) = self.timestep_builder.as_ref() {
            for value in builder.retained_wire_signature() {
                digest ^= value;
                digest = digest.wrapping_mul(0x100_0000_01b3);
            }
        }
        if let Some(work) = self.timestep_work.as_ref() {
            for value in work.retained_wire_signature() {
                digest ^= value;
                digest = digest.wrapping_mul(0x100_0000_01b3);
            }
        }
        if let Some(work) = self.aggregate_zone_work.as_ref() {
            for value in [work.stage as u64, work.phase as u64, work.copy_index as u64, work.cursor as u64, work.timestamps.len() as u64, work.values.len() as u64] {
                digest ^= value;
                digest = digest.wrapping_mul(0x100_0000_01b3);
            }
        }
        digest
    }

}
