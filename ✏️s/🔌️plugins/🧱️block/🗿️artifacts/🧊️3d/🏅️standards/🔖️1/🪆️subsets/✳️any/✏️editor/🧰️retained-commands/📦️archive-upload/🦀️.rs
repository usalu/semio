//! 📦️ A retained browser file read for the Block3D archive command.

use super::*;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{
    RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome,
    RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind,
};
use semio_framework_value::retained_clone::RetainedCloneClose;
use semio_s_plugin_block_exchange::file_base64::{
    Base64DecodeCursor, Base64Input, refusal, take_zip_base64,
};
use std::mem::{ManuallyDrop, size_of};
use super::import_snapshot::{ZipExpansion, ZipExpansionGrant, ZipExpansionStorage};

#[path = "🎮️base64-turn/🦀️.rs"]
mod base64_turn;
#[path = "🔣️json-turn/🦀️.rs"]
mod json_turn;
use json_turn::{JsonTurn, ZipJsonRead};

type ArchiveStep = ArtifactCommandWorkStep<EditorApp<Block3dPlayApp>>;
pub(super) const READ_WORK: usize = 64 * 1024;
const READING: &[u8] = br#"{"en":"Reading Block archive","de":"Block-Archiv wird gelesen"}"#;
const INTERPRETING: &[u8] = br#"{"en":"Reading Block document","de":"Block-Dokument wird gelesen"}"#;
const EXPANDING: &[u8] = br#"{"en":"Expanding Block archive","de":"Block-Archiv wird entpackt"}"#;

#[derive(Clone, Copy, Default)]
enum ArchiveRetirement { #[default] Json, Archive, Text, Bytes }

#[derive(Default)]
pub(super) struct ArchiveUpload {
    cursor: ManuallyDrop<Option<Base64DecodeCursor<'static>>>,
    text: ManuallyDrop<Option<String>>,
    bytes: ManuallyDrop<Option<Vec<u8>>>,
    expansion: ManuallyDrop<Option<ZipExpansion>>,
    json: ManuallyDrop<Option<ZipJsonRead>>,
    storage: ManuallyDrop<Option<ZipExpansionStorage>>,
    close: RetainedCloneClose,
    retirement: ArchiveRetirement,
}

impl ArchiveUpload {
    pub(super) fn receive(&mut self, command: &mut Block3dCommand, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Block3dCommand::ImportSnapshot(file) = command else { return Ok(true); };
        if self.cursor.is_some() { return Ok(true); }
        let extension = file.name.rsplit_once('.').map_or("", |(_, extension)| extension);
        if !extension.eq_ignore_ascii_case("zip") { return Ok(true); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let headers = size_of::<Option<Base64DecodeCursor<'static>>>() + size_of::<String>();
        if !cx.charge_retained_item(headers, 0, 0)? || !cx.charge_work_unit() { return Ok(false); }
        *self.cursor = take_zip_base64(&mut file.payload).unwrap_or(None);
        Ok(true)
    }

    pub(super) fn is_active(&self) -> bool { self.cursor.is_some() }

    pub(super) fn work_demand(&self) -> RetirementDemand {
        if let Some(input) = self.expansion.as_ref().and_then(ZipExpansion::snapshot).and_then(import_snapshot::archive_json_document) {
            return self.json.as_ref().map_or_else(
                || RetirementDemand { copy_bytes: size_of::<Option<ZipJsonRead>>(), depth: 1, ..Default::default() },
                |json| json.demand(input),
            );
        }

        if let Some(expansion) = self.expansion.as_ref() {
            return RetirementDemand {
                copy_bytes: expansion.next_copy(), capacity_bytes: expansion.next_capacity(),
                release_bytes: expansion.next_release(), depth: 1,
            };
        }
        let Some(cursor) = self.cursor.as_ref() else { return RetirementDemand { depth: 1, ..Default::default() }; };
        RetirementDemand {
            copy_bytes: cursor.next_copy_byte_demand(4),
            capacity_bytes: cursor.next_capacity_byte_demand(),
            depth: 1,
            ..Default::default()
        }
    }

    pub(super) fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Block3dPlayApp>>, cx: &mut StepContext<'_>) -> Result<ArchiveStep, OriginalTurnFailure> {
        let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("", |view| view.locale.as_str());
        self.advance(input.snapshot, locale, cx)
    }

    fn advance(&mut self, snapshot: &Block3dSnapshot, locale: &str, cx: &mut StepContext<'_>) -> Result<ArchiveStep, OriginalTurnFailure> {
        const PENDING: ArchiveStep = ArchiveStep::Pending { stage: "zip-read", preview: READING };
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 {
            return Ok(if self.json.is_some() {
                ArchiveStep::Pending { stage: "zip-document", preview: INTERPRETING }
            } else if self.expansion.is_some() {
                ArchiveStep::Pending { stage: "zip-expand", preview: EXPANDING }
            } else {
                PENDING
            });
        }
        let cursor = self.cursor.as_mut().ok_or_else(|| ValueError::invariant("Block archive reader was not admitted"))?;
        if cursor.completed_output().is_some() { return self.expand(snapshot, locale, cx); }
        let available = cx.retained_grant();
        let fuel = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(READ_WORK);
        let grant = RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: available.maximum_copy_bytes.min(fuel / 4 * 3),
            maximum_capacity_bytes: cursor.next_capacity_byte_demand(),
            maximum_release_bytes: 0,
            maximum_depth: 1,
        };
        if available.maximum_items < grant.maximum_items || available.maximum_depth < grant.maximum_depth ||
            available.maximum_capacity_bytes < grant.maximum_capacity_bytes { return Ok(PENDING); }
        let Some(((result, receipt), _)) = cx.with_original_effect(grant, |cx, effect| {
            *effect.actual() = Some(0);
            let (result, receipt) = base64_turn::advance(cursor, fuel, grant, &|| cx.should_yield(), &|| cx.is_cancelled());
            *effect.actual() = Some(receipt.allocated_capacity_bytes);
            (result, receipt)
        })? else { return Ok(PENDING); };
        cx.consume_work(receipt.work_units as u128);
        cx.consume_retained(RetainedCloneProgress {
            copied_items: usize::from(receipt.work_units != 0),
            copied_bytes: receipt.copied_bytes,
            retained_capacity_bytes: receipt.allocated_capacity_bytes,
            ..Default::default()
        })?;
        if receipt.allocated_capacity_bytes > grant.maximum_capacity_bytes {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Block archive output exceeded its original capacity grant").into());
        }
        if cx.is_cancelled() { return Ok(PENDING); }
        match result {
            Ok(_) if receipt.work_units == 0 => Ok(PENDING),
            Ok(_) => Ok(ArchiveStep::Progress { stage: "zip-read", preview: READING }),
            Err(error) => Ok(ArchiveStep::Complete(import_snapshot::file_answer(Err(refusal(error)), locale))),
        }
    }

    fn expand(&mut self, document: &Block3dSnapshot, locale: &str, cx: &mut StepContext<'_>) -> Result<ArchiveStep, OriginalTurnFailure> {
        const PENDING: ArchiveStep = ArchiveStep::Pending { stage: "zip-expand", preview: EXPANDING };
        const PROGRESS: ArchiveStep = ArchiveStep::Progress { stage: "zip-expand", preview: EXPANDING };
        let bytes = self.cursor.as_ref().and_then(Base64DecodeCursor::completed_output)
            .ok_or_else(|| ValueError::invariant("Block archive expansion lost its completed source"))?;
        let Some(expansion) = self.expansion.as_mut() else {
            if !cx.charge_retained_item(size_of::<Option<ZipExpansion>>(), 0, 0)? || !cx.charge_work_unit() { return Ok(PENDING); }
            return match import_snapshot::zip_expansion(bytes.len()) {
                Ok(expansion) => { *self.expansion = Some(expansion); Ok(PROGRESS) }
                Err(refusal) => Ok(ArchiveStep::Complete(import_snapshot::file_answer(Err(refusal), locale))),
            };
        };
        if let Some(snapshot) = expansion.snapshot() {
            let Some(json_source) = import_snapshot::archive_json_document(snapshot) else {
                if !cx.charge_work_unit() { return Ok(PENDING); }
                return Ok(ArchiveStep::Complete(import_snapshot::import_zip_answer(snapshot, document, locale)));
            };
            const READING_JSON: ArchiveStep = ArchiveStep::Progress { stage: "zip-document", preview: INTERPRETING };
            const WAITING_JSON: ArchiveStep = ArchiveStep::Pending { stage: "zip-document", preview: INTERPRETING };
            let Some(json) = self.json.as_mut() else {
                if !cx.charge_retained_item(size_of::<Option<ZipJsonRead>>(), 0, 0)? || !cx.charge_work_unit() {
                    return Ok(WAITING_JSON);
                }
                *self.json = Some(ZipJsonRead::new());
                return Ok(READING_JSON);
            };
            if json.output.is_some() {
                if !cx.charge_retained_item(size_of::<Option<semio_framework_value::DslValue>>(), 0, 0)? || !cx.charge_work_unit() {
                    return Ok(WAITING_JSON);
                }
                let raw = json.output.take().unwrap();
                return Ok(ArchiveStep::Complete(import_snapshot::import_zip_json_answer(snapshot, raw, document, locale)));
            }
            return Ok(match json.step(json_source, cx)? {
                JsonTurn::Pending => WAITING_JSON,
                JsonTurn::Progress => READING_JSON,
                JsonTurn::Refused => ArchiveStep::Complete(import_snapshot::file_answer(Err(semio_s_plugin_block_exchange::Refusal::Unreadable), locale)),
            });
        }
        let available = cx.retained_grant();
        let physical = RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: available.maximum_copy_bytes.min(256 * 1024),
            maximum_capacity_bytes: expansion.next_capacity(),
            maximum_release_bytes: expansion.next_release(),
            maximum_depth: 1,
        };
        if available.maximum_items < 1 || available.maximum_depth < 1 ||
            available.maximum_capacity_bytes < physical.maximum_capacity_bytes ||
            available.maximum_release_bytes < physical.maximum_release_bytes { return Ok(PENDING); }
        let grant = ZipExpansionGrant {
            work: cx.fuel_remaining().min(READ_WORK as u64),
            copy_bytes: physical.maximum_copy_bytes,
            capacity_bytes: physical.maximum_capacity_bytes,
            release_bytes: physical.maximum_release_bytes,
        };
        let Some(((step, failed_allocation), _)) = cx.with_original_effect(physical, |cx, effect| {
            *effect.actual() = Some(0);
            let result = expansion.advance(bytes, grant, &import_snapshot::keep_zip_member, &mut || !cx.is_cancelled() && !cx.should_yield());
            let failed = expansion.last_failed_allocation();
            *effect.actual() = Some(result.as_ref().map_or(failed, |step| step.allocated_bytes));
            (result, failed)
        })? else { return Ok(PENDING); };
        match step {
            Ok(step) => {
                let progress = RetainedCloneProgress {
                    copied_items: usize::from(step.work != 0), copied_bytes: step.copied_bytes,
                    retained_capacity_bytes: step.allocated_bytes, released_bytes: step.released_bytes,
                    ..Default::default()
                };
                if !progress.fits(physical) {
                    return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Block ZIP expansion exceeded its original turn grant").with_retained_progress(progress).into());
                }
                cx.consume_work(step.work as u128);
                cx.consume_retained(progress)?;
                Ok(if step.work == 0 { PENDING } else { PROGRESS })
            }
            Err(_) => {
                if failed_allocation != 0 {
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: failed_allocation, ..Default::default() })?;
                }
                Ok(ArchiveStep::Complete(import_snapshot::file_answer(Err(semio_s_plugin_block_exchange::Refusal::Unreadable), locale)))
            }
        }
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.cursor.is_none() && self.text.is_none() && self.bytes.is_none()
            && self.expansion.is_none() && self.json.is_none() && self.storage.is_none() && self.close.is_empty()
    }

    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(expansion) = self.expansion.as_ref() {
            if !expansion.decoder_is_retired() {
                return Ok(RetirementDemand { release_bytes: expansion.next_release(), depth: 1, ..Default::default() });
            }
            return Ok(RetirementDemand {
                copy_bytes: size_of::<Option<ZipExpansion>>() + size_of::<Option<ZipExpansionStorage>>(),
                depth: 1, ..Default::default()
            });
        }
        if self.cursor.is_some() {
            return Ok(RetirementDemand {
                copy_bytes: size_of::<Option<Base64DecodeCursor<'static>>>() + size_of::<String>() + size_of::<Vec<u8>>(),
                depth: 1,
                ..Default::default()
            });
        }
        match self.retirement {
            ArchiveRetirement::Json => self.close.next_owner_demands::<ZipJsonRead>(self.json.is_some(), &None, body),
            ArchiveRetirement::Archive => self.close.next_owner_demands::<ZipExpansionStorage>(self.storage.is_some(), &None, body),
            ArchiveRetirement::Text => self.close.next_owner_demands::<String>(self.text.is_some(), &None, body),
            ArchiveRetirement::Bytes => self.close.next_owner_demands::<Vec<u8>>(self.bytes.is_some(), &None, body),
        }
    }

    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            if self.expansion.is_some() {
                let result = (|| -> Result<RetainedCloneStep, ValueError> {
                    if !effect.funds(demand, 1)? || !effect.performed(1)? {
                        return Ok(RetainedCloneStep::Progress(Default::default()));
                    }
                    let expansion = self.expansion.as_mut().unwrap();
                    if !expansion.decoder_is_retired() {
                        let step = expansion.close_member_step(demand.release_bytes);
                        return Ok(RetainedCloneStep::Progress(RetainedCloneProgress {
                            copied_items: usize::from(step.work != 0), released_bytes: step.released_bytes, ..Default::default()
                        }));
                    }
                    *self.storage = Some(self.expansion.take().unwrap().into_storage());
                    Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
                })().map_err(Into::into);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
            }
            if self.cursor.is_some() {
                let result = (|| -> Result<RetainedCloneStep, ValueError> {
                    if !effect.funds(demand, 1)? || !effect.performed(1)? {
                        return Ok(RetainedCloneStep::Progress(Default::default()));
                    }
                    let parts = self.cursor.take().unwrap().into_parts();
                    let Base64Input::OwnedText(text) = parts.input else {
                        return Err(ValueError::invariant("Block ZIP reader lost the original file text"));
                    };
                    *self.text = Some(text);
                    *self.bytes = parts.output;
                    Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
                })().map_err(Into::into);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
            }
            if self.close.is_empty() {
                let turn = match self.retirement {
                    ArchiveRetirement::Json => self.close.begin_granted(&mut self.json, effect),
                    ArchiveRetirement::Archive => self.close.begin_granted(&mut self.storage, effect),
                    ArchiveRetirement::Text => self.close.begin_granted(&mut self.text, effect),
                    ArchiveRetirement::Bytes => self.close.begin_granted(&mut self.bytes, effect),
                };
                RetainedWorkPoll::Complete(RetainedWorkOutcome {
                    result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                    work: turn.work,
                })
            } else {
                self.close.step_granted(body, effect)
            }
        })?;
        if self.expansion.is_none() && self.cursor.is_none() && self.close.is_empty() {
            self.retirement = if self.json.is_some() { ArchiveRetirement::Json }
                else if self.storage.is_some() { ArchiveRetirement::Archive }
                else if self.text.is_some() { ArchiveRetirement::Text }
                else { ArchiveRetirement::Bytes };
        }
        let progress = step.progress();
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress } } else if step == InteractiveJobCloseStep::Blocked { step } else { InteractiveJobCloseStep::Pending { progress } })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
