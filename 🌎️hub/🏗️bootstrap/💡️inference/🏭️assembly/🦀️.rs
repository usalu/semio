//! 🏭️ Binds catalog products to a single process-lifetime GIS inference family.

use crate::catalog_generation::PreparedHubCatalogGenerationV1;
use semio_hub_artifact_authority::AuthorityError;
use semio_hub_gis::inference::GisMapInferenceBindingV1;
use semio_hub_inference_binding::MapInferenceProposalBindingV1;
use semio_hub_inference_committer::{GIS_MAP_DURABLE_BUDGET_ENV, GisMapDurableSourcePolicyV1, RetainedGisMapApprovalCommitterV1};
use semio_hub_inference_ledger::InferenceJobLedgerV1;
use semio_hub_inference_runtime::{HubInferenceProcessOwnerV1, HubInferenceRuntimeV1};
use semio_hub_inference_runtime_contract::GisMapApprovalCheckpointPublisherV1;
use semio_hub_runtime::startup::HubArtifactAuthority;
use semio_hub_state::{HubCatalogGenerationV1, HubState};
use std::{path::PathBuf, sync::Arc};
use tokio::sync::OnceCell;

type PublisherFactory = dyn Fn(Arc<HubArtifactAuthority>) -> Arc<dyn GisMapApprovalCheckpointPublisherV1> + Send + Sync;

pub(crate) struct HubInferenceAssemblyV1 {
    database: Arc<db::Database>,
    root: PathBuf,
    proposals: Arc<dyn MapInferenceProposalBindingV1>,
    publisher: Box<PublisherFactory>,
    owner: OnceCell<Arc<HubInferenceProcessOwnerV1>>,
}

impl HubInferenceAssemblyV1 {
    /// 🧰️ Sets up the owners that can bind GIS when a verified generation first needs it.
    pub(crate) fn new(database: Arc<db::Database>, root: PathBuf, proposals: Arc<dyn MapInferenceProposalBindingV1>, publisher: Box<PublisherFactory>) -> Self {
        Self { database, root, proposals, publisher, owner: OnceCell::new() }
    }

    /// 🧬️ Uses the same prepared catalog for the GIS binding and its checkpoint publisher.
    pub(crate) async fn bind(&self, generation: &PreparedHubCatalogGenerationV1) -> Result<Option<Arc<HubInferenceRuntimeV1>>, AuthorityError> {
        let Some(binding) = generation.gis_binding() else { return Ok(None) };
        let authority = generation.artifact_authority().cloned().ok_or_else(|| AuthorityError::Catalog("GIS Map approval requires the configured canonical artifact authority".into()))?;
        let publisher = (self.publisher)(authority);
        let owner = self.owner.get_or_try_init(|| self.open_owner(publisher.clone())).await?;
        owner.bind(binding.clone(), publisher, self.proposals.clone()).map(Arc::new).map(Some).map_err(|error| AuthorityError::Catalog(format!("GIS Map inference binding unavailable: {error:?}")))
    }

    /// 📥️ Drains the current GIS owner's idle documents before claiming a publication fence.
    pub(crate) async fn drain_current(&self, current: &HubState) -> Result<(), AuthorityError> {
        let Some(runtime) = &current.catalog_generation().inference_runtime else { return Ok(()) };
        let owner = self.owner().ok_or_else(|| AuthorityError::Catalog("inference process owner unavailable".into()))?;
        owner.reap_finished_runs().await.map_err(|error| AuthorityError::Catalog(format!("inference run collection unavailable: {error:?}")))?;
        let pause = owner.try_pause_runs().map_err(|error| AuthorityError::Catalog(format!("inference admission unavailable: {error:?}")))?
            .ok_or_else(|| AuthorityError::Catalog("inference has retained runs".into()))?;
        let authority = semio_hub_routes::captured_inference_catalog_authority(current);
        let lease = authority.retain().await.map_err(|error| AuthorityError::Catalog(format!("inference expiry authority unavailable: {error:?}")))?;
        let ledger = runtime.ledger().clone();
        let now = u64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|error| AuthorityError::Catalog(format!("inference expiry clock unavailable: {error}")))?.as_millis()).map_err(|_| AuthorityError::Catalog("inference expiry clock overflow".into()))?;
        let sweep = tokio::task::spawn_blocking(move || {
            let _lease = lease;
            ledger.expire_active_jobs_step(now).map(|_| pause)
        });
        let _pause = tokio::time::timeout(std::time::Duration::from_secs(2), sweep).await
            .map_err(|_| AuthorityError::Catalog("inference expiry step timed out".into()))?
            .map_err(|error| AuthorityError::Catalog(format!("inference expiry task unavailable: {error}")))?
            .map_err(|error| AuthorityError::Catalog(format!("inference expiry step unavailable: {error:?}")))?;
        owner.drain_idle_documents(runtime, authority).await.map_err(|error| AuthorityError::Catalog(format!("inference document drain unavailable: {error:?}")))
    }

    /// 🚦️ Holds the active owner idle or reopens its committed park under the catalog writer.
    pub(crate) fn admit_transition(&self, current: &HubCatalogGenerationV1, candidate: &HubCatalogGenerationV1) -> Result<(), AuthorityError> {
        let retiring = current.inference_runtime.is_some();
        let activating = candidate.inference_runtime.is_some();
        if !retiring && !activating { return Ok(()) }
        let owner = self.owner().ok_or_else(|| AuthorityError::Catalog("inference process owner unavailable".into()))?;
        if retiring {
            let pause = owner.try_park().map_err(|error| AuthorityError::Catalog(format!("inference quiescence unavailable: {error:?}")))?
                .ok_or_else(|| AuthorityError::Catalog("inference has retained work".into()))?;
            if !activating { pause.commit(); }
        } else if !owner.ensure_runs_open().map_err(|error| AuthorityError::Catalog(format!("inference admission unavailable: {error:?}")))? {
            return Err(AuthorityError::Catalog("inference admission is busy".into()));
        }
        Ok(())
    }

    /// 🧹️ Returns the process owner if a verified generation has created it.
    pub(crate) fn owner(&self) -> Option<&Arc<HubInferenceProcessOwnerV1>> { self.owner.get() }

    async fn open_owner(&self, publisher: Arc<dyn GisMapApprovalCheckpointPublisherV1>) -> Result<Arc<HubInferenceProcessOwnerV1>, AuthorityError> {
        let budget = match std::env::var(GIS_MAP_DURABLE_BUDGET_ENV) {
            Ok(value) => Some(value),
            Err(std::env::VarError::NotPresent) => None,
            Err(std::env::VarError::NotUnicode(_)) => return Err(AuthorityError::Catalog(format!("{GIS_MAP_DURABLE_BUDGET_ENV} must be Unicode"))),
        };
        let policy = GisMapDurableSourcePolicyV1::configured(budget.as_deref()).map_err(AuthorityError::Catalog)?;
        let root = self.root.clone();
        let ledger = tokio::task::spawn_blocking(move || {
            std::fs::create_dir_all(&root).map_err(|error| AuthorityError::Catalog(format!("inference directory unavailable: {error}")))?;
            InferenceJobLedgerV1::open(&root.join("gis-map-jobs.sqlite3")).map(Arc::new).map_err(|error| AuthorityError::Catalog(format!("inference job ledger unavailable: {error:?}")))
        }).await.map_err(|error| AuthorityError::Catalog(format!("inference ledger construction unavailable: {error}")))??;
        let wall_clock_us = || u64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_micros()).ok();
        let family = RetainedGisMapApprovalCommitterV1::<GisMapInferenceBindingV1>::new(self.database.clone(), self.database.storage().await, ledger, publisher)
            .with_durable_source_policy(policy, wall_clock_us)
            .into_process_family();
        Ok(HubInferenceProcessOwnerV1::new(Arc::new(family)))
    }
}
