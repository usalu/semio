//! 🧬️ Builds the catalog-derived part of one Hub generation without starting process supervisors.

use std::sync::Arc;
use semio_hub_artifact_authority::{AuthorityError, ValidatingCanonicalArtifactAuthority};
use semio_hub_artifact_authority::chunk_cas::ArtifactChunkCasStores;
use semio_hub_artifact_creation_service::ArtifactCreationServiceV1;
use semio_hub_directory_service::DirectoryService;
use semio_hub_inference_binding::MapInferenceProposalBindingV1;
use semio_hub_inference_catalog::{verified_gis_map_binding, VerifiedGisMapArtifactBindingV1};
use semio_hub_inference_runtime::HubInferenceRuntimeV1;
use semio_hub_runtime::startup::{DocumentOpenCatalogAuthorityV1, HubArtifactAuthority};
use semio_hub_state::HubCatalogGenerationV1;
use semio_hub_trusted_catalog::VerifiedTrustedCatalog;

/// 📦️ Retains catalog-derived products privately until their matching inference owner is supplied.
pub struct PreparedHubCatalogGenerationV1 {
    generation: HubCatalogGenerationV1,
}

impl PreparedHubCatalogGenerationV1 {
    /// 🧬️ Constructs one coherent catalog authority, creation service and optional GIS selection.
    pub fn new(catalog: Option<Arc<VerifiedTrustedCatalog>>, directory: Arc<DirectoryService>, storage: Arc<ArtifactChunkCasStores>, proposals: &dyn MapInferenceProposalBindingV1) -> Result<Self, AuthorityError> {
        let authority = catalog.as_ref().map(|catalog| Arc::new(ValidatingCanonicalArtifactAuthority::new(catalog.clone())));
        let creation = catalog.as_ref().map(|catalog| Arc::new(ArtifactCreationServiceV1::new(directory, catalog.clone(), storage)));
        let openable = catalog.as_ref().map(|catalog| -> Arc<dyn DocumentOpenCatalogAuthorityV1> { catalog.clone() });
        let gis = match catalog.as_ref() {
            Some(catalog) => verified_gis_map_binding(catalog.clone(), proposals).map_err(|error| AuthorityError::Catalog(format!("verified GIS Map inference binding rejected: {error:?}")))?,
            None => None,
        };
        Ok(Self { generation: HubCatalogGenerationV1 { artifact_authority: authority, verified_catalog: catalog, artifact_creation: creation, gis_map_binding: gis, inference_runtime: None, openable_catalog: openable } })
    }

    /// 🎯️ Borrows the exact candidate GIS selection for the process-owned runtime factory.
    pub fn gis_binding(&self) -> Option<&Arc<VerifiedGisMapArtifactBindingV1>> { self.generation.gis_map_binding.as_ref() }

    /// 🔐️ Borrows the exact candidate artifact authority for the process-owned runtime factory.
    pub fn artifact_authority(&self) -> Option<&Arc<HubArtifactAuthority>> { self.generation.artifact_authority.as_ref() }

    /// ✅️ Admits a generation only when inference retains its exact staged GIS binding.
    pub fn finish(mut self, inference: Option<Arc<HubInferenceRuntimeV1>>) -> Result<HubCatalogGenerationV1, AuthorityError> {
        match (&self.generation.gis_map_binding, &inference) {
            (None, None) => {}
            (Some(binding), Some(runtime)) if Arc::ptr_eq(binding, runtime.binding()) => {}
            _ => return Err(AuthorityError::Catalog("generation inference owner differs from its verified GIS binding".into())),
        }
        self.generation.inference_runtime = inference;
        Ok(self.generation)
    }
}
