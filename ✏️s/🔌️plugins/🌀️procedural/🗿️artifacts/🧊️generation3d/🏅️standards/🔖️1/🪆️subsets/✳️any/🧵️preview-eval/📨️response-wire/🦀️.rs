//! 📨️ Routes large preview replies through a measured original command wire.
use semio_framework::{action_bus::RetainedToolWireInput, Fault};
use semio_framework_dsl_record::{native_encoding::FieldProjectionSource, BorrowedDslVariants};
use semio_framework_job::{OriginalConstructionAdmission, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{
    retained_clone::{NativeAllocationIdentity, RetainedCloneClose},
    retirement::RetireOwned,
    DslValue, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind,
};
use semio_plugin_command::command_admission::original_typed_command::{original_wire::ArtifactPreparedOperationSource, ArtifactOriginalCommandWire as Wire};
use semio_plugin_decl_app::tool_contract::{ArtifactOriginalCommandProducer, ArtifactOriginalCommandProducerFactory, OriginalCommandBirth};
use semio_plugin_job::original_steps::{begun, built, built_with, construction, fixed, receipt, retired, retired_poll, unbuilt, unit as stepped};
use std::{
    marker::PhantomData,
    mem::{size_of, ManuallyDrop},
};

fn invalid() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, "preview response wire lost its original owner")
}
fn source<C: BorrowedDslVariants + FieldProjectionSource>(command: &C) -> ArtifactPreparedOperationSource<'_> {
    let (_, ordinal, spec) = command.projected_borrowed_variant_identity();
    ArtifactPreparedOperationSource::Pack { tag: ordinal as u64, body: command, spec }
}
/// 📨️ Commands whose extension responses use the paged wire.
pub const RESPONSE_TOOL_IDS: &[&str] = &["flowEvalResolve", "flowTessellateResolve"];
fn response(action: &str) -> bool {
    RESPONSE_TOOL_IDS.contains(&action)
}
/// 📏️ The independently declared assembled command ingress ceiling.
pub const MAXIMUM_WIRE_BYTES: usize = semio_framework_replication_command_ingress::COMMAND_MAXIMUM_BYTES;
const SELECT: u8 = 0;
const DELEGATE: u8 = 1;
const BIRTH: u8 = 2;
const WIRE_BIRTH: u8 = 3;
const WIRE_STEP: u8 = 4;
const WIRE_TAKE: u8 = 5;
const WIRE_CLOSE: u8 = 6;
const READY: u8 = 7;
const TAKEN: u8 = 8;

/// 🏭️ Routes only extension replies through the bounded borrowed codec.
pub struct ResponseCommandBridge<C: RetireOwned + Send + Sync + 'static> {
    pub birth: OriginalCommandBirth<C>,
    pub fallback: &'static dyn ArtifactOriginalCommandProducerFactory<C>,
    pub maximum: usize,
}
struct Producer<C: RetireOwned + Send + Sync + 'static> {
    binding: OriginalSourceBinding,
    decoder: (NativeAllocationIdentity, u64),
    body: usize,
    birth: OriginalCommandBirth<C>,
    fallback: &'static dyn ArtifactOriginalCommandProducerFactory<C>,
    maximum: usize,
    child: ManuallyDrop<Option<Box<dyn ArtifactOriginalCommandProducer<C>>>>,
    command: ManuallyDrop<Option<Box<C>>>,
    wire: ManuallyDrop<Option<Box<Wire<C>>>>,
    input: ManuallyDrop<Option<RetainedToolWireInput>>,
    failure: ManuallyDrop<Option<semio_framework_job::OriginalConstructionFailure>>,
    retirement: RetainedCloneClose,
    construction: OriginalConstructionAdmission,
    unit: Option<()>,
    phase: u8,
    closing: bool,
    marker: PhantomData<C>,
}
impl<C: RetireOwned + Send + Sync + BorrowedDslVariants + FieldProjectionSource + 'static> ArtifactOriginalCommandProducerFactory<C> for ResponseCommandBridge<C> {
    fn birth_demands(&self) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand { capacity_bytes: size_of::<Producer<C>>(), ..fixed::<Producer<C>>() })
    }
    fn admit(&self, cx: &mut StepContext<'_>, admission: &mut OriginalConstructionAdmission, output: &mut Option<Box<dyn ArtifactOriginalCommandProducer<C>>>) -> Result<bool, OriginalTurnFailure> {
        let d = self.birth_demands()?;
        let binding = OriginalSourceBinding::borrow(cx);
        let body = cx.retained_grant().maximum_copy_bytes;
        built_with(cx, admission, output, construction(d), |control| {
            Ok((
                Box::new(Producer::<C> {
                    binding,
                    decoder: (control.ledger_identity(), control.retirement_recipient_identity().ok_or_else(invalid)?),
                    body,
                    birth: self.birth,
                    fallback: self.fallback,
                    maximum: self.maximum,
                    child: ManuallyDrop::new(None),
                    command: ManuallyDrop::new(None),
                    wire: ManuallyDrop::new(None),
                    input: ManuallyDrop::new(None),
                    failure: ManuallyDrop::new(None),
                    retirement: Default::default(),
                    construction: Default::default(),
                    unit: None,
                    phase: SELECT,
                    closing: false,
                    marker: PhantomData,
                }) as Box<dyn ArtifactOriginalCommandProducer<C>>,
                receipt(d),
            ))
        })
    }
}
impl<C: RetireOwned + Send + Sync + BorrowedDslVariants + FieldProjectionSource + 'static> Producer<C> {
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.binding.matches(cx) || cx.native_receiving_identity() != Some(self.decoder) {
            return Err(invalid().into());
        }
        Ok(())
    }
    fn empty(&self) -> bool {
        self.child.is_none() && self.command.is_none() && self.wire.is_none() && self.input.is_none() && self.failure.is_none() && self.retirement.is_empty()
    }
    fn wire_quote(&self) -> Result<RetirementDemand, ValueError> {
        let Some(wire) = self.wire.as_ref() else { return Ok(fixed::<u8>()) };
        if wire.terminal_is_empty() {
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<Box<Wire<C>>>>(), ..Wire::<C>::release_demands() });
        }
        wire.close_demands()
    }
    fn close_wire(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(wire) = self.wire.as_mut() else { return Ok(true) };
        if !wire.terminal_is_empty() {
            wire.close_step(cx)?;
            return Ok(false);
        }
        let d = self.wire_quote()?;
        retired(cx, d, |effect| {
            if !effect.performed(1)? {
                return Err(invalid());
            }
            self.wire.take();
            Ok(RetainedCloneStep::Complete(receipt(d)))
        })?;
        Ok(false)
    }
    fn child_quote(&self) -> Result<RetirementDemand, ValueError> {
        let Some(child) = self.child.as_ref() else { return Ok(fixed::<u8>()) };
        if child.terminal_is_empty() {
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<Box<dyn ArtifactOriginalCommandProducer<C>>>>(), release_bytes: self.fallback.birth_demands()?.capacity_bytes, depth: 1, ..Default::default() });
        }
        child.close_demands(self.body)
    }
    fn close_child(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(child) = self.child.as_mut() else { return Ok(true) };
        if !child.terminal_is_empty() {
            child.close_step(cx)?;
            return Ok(false);
        }
        let d = self.child_quote()?;
        retired(cx, d, |effect| {
            if !effect.performed(1)? {
                return Err(invalid());
            }
            self.child.take();
            Ok(RetainedCloneStep::Complete(receipt(d)))
        })?;
        Ok(false)
    }
    fn close_quote(&self) -> Result<RetirementDemand, ValueError> {
        if !self.closing {
            return Ok(fixed::<bool>());
        }
        if self.construction.failure_untaken() && self.failure.is_none() {
            return Ok(self.construction.take_failure_demand().physical());
        }
        if self.child.is_some() {
            return self.child_quote();
        }
        if self.wire.is_some() {
            return self.wire_quote();
        }
        if !self.retirement.is_empty() {
            return self.retirement.demands(self.body);
        }
        if self.failure.is_some() {
            return self.retirement.next_owner_demands::<semio_framework_job::OriginalConstructionFailure>(true, &None, self.body);
        }
        if self.command.is_some() {
            return self.retirement.next_owner_demands::<Box<C>>(true, &None, self.body);
        }
        if self.input.is_some() {
            return self.retirement.next_owner_demands::<RetainedToolWireInput>(true, &None, self.body);
        }
        Ok(self.construction.close_demand())
    }
}
impl<C: RetireOwned + Send + Sync + BorrowedDslVariants + FieldProjectionSource + 'static> ArtifactOriginalCommandProducer<C> for Producer<C> {
    fn demands(&self, action: &str, args: &Option<DslValue>, fault: &Option<Fault>, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.closing {
            return self.close_quote();
        }
        match self.phase {
            SELECT => Ok(fixed::<u8>()),
            DELEGATE => match self.child.as_ref() {
                Some(child) => child.demands(action, args, fault, body),
                None => self.fallback.birth_demands(),
            },
            BIRTH => Ok(RetirementDemand { copy_bytes: 2 * size_of::<Option<Box<C>>>() + size_of::<usize>(), capacity_bytes: size_of::<C>(), depth: 1, ..Default::default() }),
            WIRE_BIRTH => Ok(Wire::<C>::birth_demands()),
            WIRE_STEP => self.wire.as_ref().ok_or_else(invalid)?.demands(),
            WIRE_TAKE => self.wire.as_ref().ok_or_else(invalid)?.take_demands(),
            WIRE_CLOSE => self.wire_quote(),
            READY => self.take_demands(),
            _ => Err(invalid()),
        }
    }
    fn advance(&mut self, action: &str, args: &mut Option<DslValue>, fault: &mut Option<Fault>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing {
            return Err(invalid().into());
        }
        if cx.is_cancelled() {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "preview response wire cancelled").into());
        }
        if self.ready() {
            return Ok(true);
        }
        let d = self.demands(action, args, fault, self.body)?;
        match self.phase {
            SELECT => {
                stepped(cx, &mut self.construction, &mut self.unit, d, || {
                    self.phase = if response(action) { BIRTH } else { DELEGATE };
                    Ok(())
                })?;
            }
            DELEGATE => {
                if let Some(child) = self.child.as_mut() {
                    child.advance(action, args, fault, cx)?;
                } else {
                    self.fallback.admit(cx, &mut self.construction, &mut self.child)?;
                }
            }
            BIRTH => {
                let mut refused = None;
                let result = built(cx, &mut self.construction, &mut self.command, construction(d), || match (self.birth)(action, args, fault) {
                    Ok(command) => Ok((Box::new(command), receipt(d))),
                    Err(fault) => {
                        refused = Some(fault);
                        Err(invalid())
                    }
                });
                if let Some(fault) = refused {
                    return Err(fault.into());
                }
                result?;
                if self.command.is_some() {
                    self.phase = WIRE_BIRTH
                }
            }
            WIRE_BIRTH => {
                if Wire::admit(&mut self.command, source::<C>, self.maximum, cx, &mut self.construction, &mut self.wire)? && self.wire.is_some() {
                    self.phase = WIRE_STEP
                }
            }
            WIRE_STEP => {
                if self.wire.as_mut().ok_or_else(invalid)?.advance(cx)? {
                    self.phase = WIRE_TAKE
                }
            }
            WIRE_TAKE => {
                if self.wire.as_mut().ok_or_else(invalid)?.take_into(&mut self.command, &mut self.input, cx)? {
                    self.phase = WIRE_CLOSE
                }
            }
            WIRE_CLOSE => {
                if self.close_wire(cx)? {
                    stepped(cx, &mut self.construction, &mut self.unit, fixed::<u8>(), || {
                        self.phase = READY;
                        Ok(())
                    })?;
                }
            }
            _ => return Err(invalid().into()),
        }
        Ok(self.ready())
    }
    fn ready(&self) -> bool {
        !self.closing && (self.phase == READY && self.command.is_some() && self.input.is_some() || self.phase == DELEGATE && self.child.as_ref().is_some_and(|child| child.ready()))
    }
    fn take_demands(&self) -> Result<RetirementDemand, ValueError> {
        if self.phase == DELEGATE {
            return self.child.as_ref().ok_or_else(invalid)?.take_demands();
        }
        if !self.ready() {
            return Err(invalid());
        }
        Ok(fixed::<(Option<Box<C>>, Option<Box<C>>, Option<RetainedToolWireInput>, Option<RetainedToolWireInput>, u8)>())
    }
    fn take_into(&mut self, command: &mut Option<Box<C>>, wire: &mut Option<RetainedToolWireInput>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.phase == DELEGATE {
            return self.child.as_mut().ok_or_else(invalid)?.take_into(command, wire, cx);
        }
        if command.is_some() || wire.is_some() {
            return Err(invalid().into());
        }
        let d = self.take_demands()?;
        stepped(cx, &mut self.construction, &mut self.unit, d, || {
            *command = self.command.take();
            *wire = self.input.take();
            self.phase = TAKEN;
            Ok(())
        })?;
        Ok(self.phase == TAKEN)
    }
    fn close_demands(&self, _body: usize) -> Result<RetirementDemand, ValueError> {
        self.close_quote()
    }
    fn close_items(&self) -> usize {
        if self.construction.failure_untaken() && self.failure.is_none() {
            self.construction.take_failure_demand().items
        } else if let Some(child) = self.child.as_ref().filter(|child| !child.terminal_is_empty()) {
            child.close_items()
        } else {
            1
        }
    }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.terminal_is_empty() {
            return Ok(true);
        }
        if !self.closing {
            let d = fixed::<bool>();
            retired(cx, d, |effect| {
                if !effect.performed(1)? {
                    return Err(invalid());
                }
                self.closing = true;
                Ok(RetainedCloneStep::Progress(receipt(d)))
            })?;
            return Ok(false);
        }
        if self.construction.failure_untaken() && self.failure.is_none() {
            self.construction.take_failure_into_step(&mut self.failure, cx)?;
            return Ok(false);
        }
        if self.child.is_some() {
            self.close_child(cx)?;
            return Ok(false);
        }
        if self.wire.is_some() {
            self.close_wire(cx)?;
            return Ok(false);
        }
        if self.empty() {
            return unbuilt(cx, &mut self.construction);
        }
        let d = self.close_quote()?;
        let body = self.body;
        if !self.retirement.is_empty() {
            retired_poll(cx, d, |effect| self.retirement.step_granted(body, effect))?;
        } else if self.failure.is_some() {
            begun(cx, d, |effect| self.retirement.begin_granted(&mut self.failure, effect))?;
        } else if self.command.is_some() {
            begun(cx, d, |effect| self.retirement.begin_granted(&mut self.command, effect))?;
        } else if self.input.is_some() {
            begun(cx, d, |effect| self.retirement.begin_granted(&mut self.input, effect))?;
        }
        Ok(false)
    }
    fn terminal_is_empty(&self) -> bool {
        self.empty() && self.construction.terminal_is_empty()
    }
}
impl<C: RetireOwned + Send + Sync + 'static> Drop for Producer<C> {
    fn drop(&mut self) {
        assert!(
            std::thread::panicking() || (self.child.is_none() && self.command.is_none() && self.wire.is_none() && self.input.is_none() && self.failure.is_none() && self.retirement.is_empty() && self.construction.terminal_is_empty()),
            "preview response wire requires funded closure"
        )
    }
}
