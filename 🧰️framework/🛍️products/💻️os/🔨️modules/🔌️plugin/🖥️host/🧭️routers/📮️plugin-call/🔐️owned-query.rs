//! 🔐️ A protected query holds its exact registered origin and finite Source through paid retirement.
use super::{compound_failure, failure_error, read_cause, receive_result, RefusalCause};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_plugin_guest_contract::PluginHostError;
use semio_plugin_host_guest_runtime::{CompiledHandle, GuestRuntimes};
use semio_plugin_host_post_turn_relay::{
    origin_registry, retire_query_registration_failure, GuestRelayAdmissionFailure, GuestRelayBytes,
    GuestRelayNativeOrigin, GuestRelayOperation, GuestRelayOperationAdmission, GuestRelayOperationStatus,
    GuestRelayWakeDriver, OriginalQueryLeaseAcquirer, RuntimeActorId,
};
use std::mem::ManuallyDrop;
use std::sync::Arc;

use GuestRelayOperationStatus::{Complete, Failed, Pending};

/// 🎫️ Owns registration, admission and the query operation before any async work begins.
pub struct GuestRelayOwnedQueryCall {
    actor: RuntimeActorId,
    identity: u64,
    origin: Option<GuestRelayNativeOrigin>,
    driver: Option<GuestRelayWakeDriver>,
    admission: Option<GuestRelayOperationAdmission>,
    operation: Option<GuestRelayOperation>,
    registration_failure: ManuallyDrop<Option<GuestRelayAdmissionFailure>>,
}

impl GuestRelayOwnedQueryCall {
    /// 🌱️ Starts an empty owner for one genuine per-operation driver.
    pub fn new(driver: GuestRelayWakeDriver, actor: RuntimeActorId) -> Self {
        Self {
            actor,
            identity: origin_registry::next_identity(),
            origin: None,
            driver: Some(driver),
            admission: None,
            operation: None,
            registration_failure: ManuallyDrop::new(None),
        }
    }

    /// ▶️ Binds the compiled origin, admits the trusted lease and runs one bounded guest job.
    pub async fn run(
        &mut self,
        runtime: &Arc<GuestRuntimes>,
        compiled: &CompiledHandle,
        kind: &'static str,
        mut input: GuestRelayBytes<'_>,
        acquire: &mut OriginalQueryLeaseAcquirer<'_>,
    ) -> Result<Vec<u8>, PluginHostError> {
        if !matches!(runtime.as_ref(), GuestRuntimes::Owned(_)) {
            return Err(PluginHostError::Plugin("protected query requires the native owned guest".into()));
        }
        if self.register(runtime, compiled).await != Complete {
            return Err(self.failed("protected query origin registration failed").await);
        }
        let driver = self.driver.take().ok_or_else(|| PluginHostError::Plugin("protected query driver is absent".into()))?;
        let origin = self.origin.expect("completed protected query registration has an origin");
        let admission = self.admission.insert(GuestRelayOperationAdmission::new(driver, self.actor, origin));
        if admission.admit(&mut self.operation).await != Complete {
            return Err(self.failed("protected query operation admission failed").await);
        }
        let operation = self.operation.as_mut().ok_or_else(|| PluginHostError::Plugin("protected query operation is absent".into()))?;
        if operation.acquire_original_query_lease_from(acquire).await != Complete {
            return Err(self.failed("protected query authority admission failed").await);
        }
        if operation.run_bytes_from(kind, &mut input).await != Complete {
            return Err(self.failed("protected query guest job failed").await);
        }
        let (driver, result) = operation.result_parts();
        receive_result(driver, result, kind).await
    }

    async fn register(&mut self, runtime: &Arc<GuestRuntimes>, compiled: &CompiledHandle) -> GuestRelayOperationStatus {
        let Some(driver) = self.driver.as_ref() else { return Failed };
        if self.registration_failure.is_some() || self.origin.is_some() {
            return Failed;
        }
        let mut idle = 0;
        let mut previous = None;
        loop {
            let result = driver.dispatch_operation_step(false, false, |cx| {
                origin_registry::register_step(self.identity, runtime, compiled, &mut self.origin, cx)?;
                Ok(())
            });
            match result {
                Ok(true) if self.origin.is_some() => return Complete,
                Err(error) => {
                    *self.registration_failure = Some(error);
                    driver.abandon_operation();
                    return Failed;
                }
                Ok(_) => {}
            }
            let remaining = driver.original_remaining().ok();
            idle = if remaining.is_some() && remaining == previous { idle + 1 } else { 0 };
            if idle >= 65536 || driver.operation_abandoned() {
                *self.registration_failure = Some(ValueError::literal(ValueRefusalKind::WorkLimit, "protected query origin registration lost progress").into());
                driver.abandon_operation();
                return Failed;
            }
            previous = remaining;
            semio_framework_async::yield_once().await;
        }
    }

    async fn failed(&mut self, message: &'static str) -> PluginHostError {
        match self.retire_refusal().await {
            Ok(Some(error)) | Err(error) => error,
            Ok(None) => PluginHostError::Plugin(message.into()),
        }
    }

    /// 🧯️ Receives the complete refusal under the same Source before handing back its owner.
    pub async fn retire_refusal(&mut self) -> Result<Option<PluginHostError>, PluginHostError> {
        let mut cause = RefusalCause::default();
        let mut read = |failure: &GuestRelayAdmissionFailure, cx: &mut StepContext<'_>| read_cause(&mut cause, failure, cx);
        let retired = if let Some(operation) = self.operation.as_mut() {
            operation.retire_refusal(&mut read).await
        } else if let Some(admission) = self.admission.as_mut() {
            admission.retire_refusal(&mut read).await
        } else if let Some(driver) = self.driver.as_ref() {
            retire_query_registration_failure(driver, &mut self.registration_failure, &mut read).await
        } else {
            Ok(())
        };
        match retired {
            Ok(()) => Ok(cause.seen.then(|| cause.into_error())),
            Err(error) if cause.seen => Err(compound_failure(cause.into_error(), failure_error(error))),
            Err(error) => Err(failure_error(error)),
        }
    }

    /// ♻️ Returns the native Home before releasing the exact registered aliases and Source.
    pub async fn close(&mut self, runtime: &Arc<GuestRuntimes>, compiled: &CompiledHandle) -> GuestRelayOperationStatus {
        if self.registration_failure.is_some() {
            return Failed;
        }
        let identity = self.identity;
        let had_origin = self.origin.is_some();
        let origin = &mut self.origin;
        let mut release_origin = |cx: &mut StepContext<'_>| -> Result<bool, OriginalTurnFailure> {
            if origin.is_none() || origin_registry::close_step(identity, runtime, compiled, cx)? {
                *origin = None;
                return Ok(true);
            }
            Ok(false)
        };
        if let Some(operation) = self.operation.as_mut() {
            let status = operation.close_with_origin(&mut release_origin).await;
            if status == Complete {
                self.operation.take();
                self.admission.take();
            }
            return status;
        }
        if let Some(admission) = self.admission.as_mut() {
            let status = admission.close_with_origin(&mut release_origin).await;
            if status == Complete {
                self.admission.take();
            }
            return status;
        }
        let Some(driver) = self.driver.as_ref() else { return Complete };
        if had_origin {
            let mut closed = false;
            match driver.dispatch_operation_step(false, true, |cx| {
                closed = release_origin(cx)?;
                Ok(())
            }) {
                Ok(_) if !closed => return Pending,
                Err(error) => {
                    *self.registration_failure = Some(error);
                    return Failed;
                }
                Ok(_) => {}
            }
        }
        match driver.close_operation().await {
            Ok(()) => {
                self.driver.take();
                Complete
            }
            Err(error) => {
                *self.registration_failure = Some(error);
                Failed
            }
        }
    }

    /// 🔎️ Tests whether the operation, registry and Source have returned every owner.
    pub fn terminal_is_empty(&self) -> bool {
        self.origin.is_none()
            && self.driver.is_none()
            && self.admission.is_none()
            && self.operation.is_none()
            && self.registration_failure.is_none()
    }
}

impl Drop for GuestRelayOwnedQueryCall {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "protected query requires complete Source retirement");
    }
}
