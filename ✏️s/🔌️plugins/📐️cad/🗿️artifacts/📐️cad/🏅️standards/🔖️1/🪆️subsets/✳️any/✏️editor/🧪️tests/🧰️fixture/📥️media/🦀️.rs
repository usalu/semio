//! 📥️ The cad media and import fixture library: document loading, geometry media import and document-archive admission, instantiated ONCE for `EditorApp<CadPlayApp>` behind non-generic `#[inline(never)]` functions with boxed futures.

use semio_plugin::ActionMeta;
use semio_s_artifact_cad_cad_editor_fixture_dispatch::{CadApp, Erased};

type Identity<'a> = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'a>;
type Cx<'a> = semio_framework_job::StepContext<'a>;
type Turn<'a, T> = Erased<'a, Result<T, semio_framework_job::OriginalTurnFailure>>;

/// 📄️ [`semio_plugin::artifact_app_laws::load_document`] for the cad app, instantiated once here.
#[inline(never)]
pub fn load_document<'a>(app: &'a mut CadApp, files: &'a semio_os_kernel::os_store::serialization::ArtifactPackFiles, identity: &'a mut Identity<'_>, cx: &'a mut Cx<'_>) -> Turn<'a, ()> {
    Box::pin(semio_plugin::artifact_app_laws::load_document(app, files, identity, cx))
}

/// 📏️ [`semio_plugin::artifact_app_laws::load_document_measured`] for the cad app, instantiated once here.
#[inline(never)]
pub fn load_document_measured<'a>(app: &'a mut CadApp, files: &'a semio_os_kernel::os_store::serialization::ArtifactPackFiles, identity: &'a mut Identity<'_>, cx: &'a mut Cx<'_>) -> Turn<'a, semio_plugin::artifact_app_laws::DocumentLoadMeasure> {
    Box::pin(semio_plugin::artifact_app_laws::load_document_measured(app, files, identity, cx))
}

/// 🖼️ [`semio_plugin::artifact_app_laws::import_media`] for the cad app, instantiated once here.
#[inline(never)]
pub fn import_media<'a>(app: &'a mut CadApp, port: &'a str, media: semio_plugin::Media, meta: &'a ActionMeta, cx: &'a mut Cx<'_>) -> Turn<'a, semio_framework::kernel::InvocationResult> {
    Box::pin(semio_plugin::artifact_app_laws::import_media(app, port, media, meta, cx))
}

/// 🗜️ [`semio_plugin::artifact_app_laws::admit_document_archive_load`] for the cad app, instantiated once here.
#[inline(never)]
pub fn admit_document_archive_load(app: &mut CadApp, operation: u64, archive: semio_os_kernel::DocumentArchivePack, cx: &mut Cx<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    semio_plugin::artifact_app_laws::admit_document_archive_load(app, operation, archive, cx)
}

/// ✅️ [`semio_plugin::artifact_app_laws::settle_document_archive_load`] for the cad app, instantiated once here.
#[inline(never)]
pub fn settle_document_archive_load<'a>(app: &'a mut CadApp, operation: u64, identity: &'a mut Identity<'_>, cx: &'a mut Cx<'_>) -> Turn<'a, ()> {
    Box::pin(semio_plugin::artifact_app_laws::settle_document_archive_load(app, operation, identity, cx))
}
