//! 📦️ Stages one authenticated native roster selection and constructs its bridge entry.

use super::{load_resolved_program, ProgramBridgeEntry};
use semio_os_kernel::os_directory::client::{ExactFileProgress, ExecutionTargetModuleStore, VerifiedSpaceNativePluginPackageV1};
use semio_os_kernel::os_directory::schema::native_plugin_roster::{valid_native_roster_space_id, SpaceNativePluginRosterV1};
use semio_os_kernel::os_component_receipt::{ComponentProfileV1, ComponentReceiptV1, COMPONENT_RECEIPT_MAX_BYTES};
use semio_framework_async::OperationContext;

/// 📈️ Observable steps while staging one native roster package.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRosterStagingStep { Verifying, Staging, VerifyingBytes { completed: u64, total: u64 }, CheckingCacheBytes { completed: u64, total: u64 }, WritingBytes { completed: u64, total: u64 }, Loading, Ready }

/// 📦️ Stages exact roster bytes and returns an entry only after release receipt and descriptor validation.
pub async fn stage_roster_native_program(
    ctx: &OperationContext,
    store: &ExecutionTargetModuleStore,
    roster: &SpaceNativePluginRosterV1,
    acquired: &VerifiedSpaceNativePluginPackageV1,
    mut progress: impl FnMut(NativeRosterStagingStep),
) -> Result<ProgramBridgeEntry, String> {
    if ctx.cancel.is_cancelled().await { return Err("native roster staging cancelled".into()); }
    progress(NativeRosterStagingStep::Verifying);
    if roster.schema != "semio.hub.space-native-roster/v1" || !valid_native_roster_space_id(&roster.space_id) || !roster.roster.validate()
        || acquired.space_id != roster.space_id || acquired.roster_identity != roster.roster.identity
        || !roster.roster.packages.iter().any(|package| package == &acquired.package) {
        return Err("native roster selection differs from the authenticated roster".into());
    }
    let package = &acquired.package;
    if acquired.receipt.len() > COMPONENT_RECEIPT_MAX_BYTES || semio_framework_hash::sha256_hex(&acquired.receipt) != package.receipt_sha256 {
        return Err("native roster receipt digest differs".into());
    }
    let receipt = ComponentReceiptV1::decode_canonical(&acquired.receipt).map_err(|error| error.to_string())?;
    receipt.binds(ComponentProfileV1::Release, &package.plugin_id, &package.package_id, &package.component_sha256, &package.descriptor_sha256).map_err(|error| error.to_string())?;
    if receipt.wasm_bytes != acquired.component.len() as u64 { return Err("native roster component length differs from receipt".into()); }
    if ctx.cancel.is_cancelled().await { return Err("native roster staging cancelled".into()); }
    progress(NativeRosterStagingStep::Staging);
    let files = store.admit_exact_files(&ctx.cancel, &package.component_sha256, &acquired.component, &package.descriptor_sha256, &acquired.descriptor, |step| progress(match step {
        ExactFileProgress::Verifying { completed, total } => NativeRosterStagingStep::VerifyingBytes { completed, total },
        ExactFileProgress::CheckingCache { completed, total } => NativeRosterStagingStep::CheckingCacheBytes { completed, total },
        ExactFileProgress::Writing { completed, total } => NativeRosterStagingStep::WritingBytes { completed, total },
    })).await.map_err(|error| error.to_string())?;
    if ctx.cancel.is_cancelled().await { return Err("native roster staging cancelled".into()); }
    progress(NativeRosterStagingStep::Loading);
    let entry = load_resolved_program(&package.plugin_id, &files.component, &files.descriptor, &receipt).await?;
    let mut dependencies: Vec<_> = entry.manifest.dependencies.iter().map(|d| (d.plugin_id.clone(), d.version.to_string())).collect();
    dependencies.sort();
    let expected: Vec<_> = package.dependencies.iter().map(|d| (d.plugin_id.clone(), d.version.clone())).collect();
    let mut tags = entry.manifest.tags.clone();
    tags.sort();
    if entry.package_id.as_deref() != Some(package.package_id.as_str()) || entry.manifest.version != package.version || dependencies != expected || tags != package.tags {
        return Err("native descriptor metadata differs from roster".into());
    }
    if ctx.cancel.is_cancelled().await { return Err("native roster staging cancelled".into()); }
    progress(NativeRosterStagingStep::Ready);
    Ok(entry)
}
