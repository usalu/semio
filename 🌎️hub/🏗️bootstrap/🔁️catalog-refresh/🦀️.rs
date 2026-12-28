//! 🔄️ Prepares protected filesystem publications and swaps complete Hub catalog generations.

use std::{future::Future, path::PathBuf, sync::Arc, time::Duration};

use semio_framework_trace::record::{TraceOutcome, TraceRecord, Tracer};
use semio_hub_artifact_authority::{AuthorityError, AuthorityLimits, OperationContext};
use semio_hub_native_openable::NativeCodecProviderSetV1;
use semio_hub_runtime::startup::{StartupCancellationV1, StartupCatalogControl, StartupProgressCellV1, TRUSTED_CATALOG_STARTUP_STALL_BOUND_MS, verify_pending_catalog_guests};
use semio_hub_state::{HubCatalogGenerationV1, HubCatalogPublisherV1, HubState};
use semio_hub_trusted_catalog::{TrustedCatalogLoader, VerifiedTrustedCatalog};
use tokio::{task::JoinSet, time::{Instant, sleep_until}};

const POINTER_INTERVAL: Duration = Duration::from_secs(2);
const MAX_FAILURE_INTERVAL: Duration = Duration::from_secs(30);

/// 🛰️ Watches one process-owned selector until shutdown, retaining the current generation on refusal.
pub async fn watch_catalog<B, F, A>(
    data_dir: PathBuf,
    state: HubState,
    publisher: HubCatalogPublisherV1,
    tracer: Tracer,
    cancellation: StartupCancellationV1,
    progress: StartupProgressCellV1,
    prepare_generation: B,
    admit_generation: A,
) where
    B: Fn(Arc<HubCatalogGenerationV1>, Arc<VerifiedTrustedCatalog>) -> F,
    F: Future<Output = Result<Arc<HubCatalogGenerationV1>, AuthorityError>>,
    A: Fn(&HubCatalogGenerationV1, &HubCatalogGenerationV1) -> Result<(), AuthorityError>,
{
    let providers = NativeCodecProviderSetV1::linked();
    let mut guest_verification = JoinSet::new();
    if let Some(catalog) = state.catalog_current.snapshot().verified_catalog.clone() {
        guest_verification.spawn(verify_pending_catalog_guests(catalog, tracer.clone(), cancellation.clone(), progress.clone()));
    }
    let mut interval = POINTER_INTERVAL;
    let mut previous_failure = None;
    while !cancellation.is_cancelled() {
        let candidate_progress = StartupProgressCellV1::default();
        let control = StartupCatalogControl::new(tracer.clone(), cancellation.clone(), candidate_progress.clone());
        let published = async {
            let context = OperationContext::stall_bounded(TRUSTED_CATALOG_STARTUP_STALL_BOUND_MS, AuthorityLimits::maximum(), &control)?;
            let previous = state.catalog_current.snapshot();
            let selected = previous.verified_catalog.as_ref().and_then(|catalog| catalog.current_pointer_token());
            let Some(prepared) = TrustedCatalogLoader::prepare_changed_current(&data_dir, &providers, &candidate_progress.catalog, selected, &context).await? else { return Ok::<_, AuthorityError>(None) };
            let catalog = prepared.catalog().clone();
            let generation = prepare_generation(previous.clone(), catalog.clone()).await?;
            if !generation.verified_catalog.as_ref().is_some_and(|verified| Arc::ptr_eq(verified, &catalog)) {
                return Err(AuthorityError::Catalog("live products do not share the verified catalog owner".into()));
            }
            let fenced = prepared.fence(&context).await?;
            let lease = publisher.claim(&previous).await.ok_or_else(|| AuthorityError::Catalog("live catalog publication lease unavailable".into()))?;
            let committed = fenced.commit(&context)?;
            admit_generation(&previous, &generation)?;
            lease.publish(generation, &state.document_open_plans, &state.socket_grants);
            drop(committed);
            Ok(Some(catalog))
        }.await;
        match published {
            Ok(catalog) => {
                interval = POINTER_INTERVAL;
                previous_failure = None;
                if let Some(catalog) = catalog {
                    state.note("server.catalog.publication", TraceOutcome::Ok, &format!("live generation={}", catalog.generation_id()));
                    guest_verification.abort_all();
                    guest_verification.spawn(verify_pending_catalog_guests(catalog, tracer.clone(), cancellation.clone(), candidate_progress));
                }
            }
            Err(_) if cancellation.is_cancelled() => break,
            Err(error) => {
                interval = (interval * 2).min(MAX_FAILURE_INTERVAL);
                let detail = error.to_string();
                if previous_failure.as_ref() != Some(&detail) {
                    let mut record = TraceRecord::new("server.catalog.publication", TraceOutcome::Refused);
                    record.detail = Some(format!("live selection retained previous generation: {detail}"));
                    tracer.emit(record);
                    previous_failure = Some(detail);
                }
            }
        }
        let wake = sleep_until(Instant::now() + interval);
        tokio::pin!(wake);
        loop {
            tokio::select! {
                _ = &mut wake => break,
                _ = guest_verification.join_next(), if !guest_verification.is_empty() => {}
            }
        }
    }
    guest_verification.shutdown().await;
}
