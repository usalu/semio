//! 📇️ Authenticated native plugin roster discovery through the Directory transport.

use super::{encode_url_component, DirectoryClient, DirectoryClientError, DirectoryTransport, TransportError};
use crate::schema::native_plugin_roster::{valid_native_roster_space_id, SpaceNativePluginRosterV1, SPACE_NATIVE_PLUGIN_ROSTER_MAX_BYTES};
use semio_framework_async::OperationContext;

impl<T: DirectoryTransport> DirectoryClient<T> {
    /// 🔎️ Reads the current verified native package roster for the authenticated space.
    pub async fn space_native_plugin_roster(&self, ctx: &OperationContext, space_id: &str) -> Result<SpaceNativePluginRosterV1, DirectoryClientError> {
        if ctx.cancel.is_cancelled().await { return Err(DirectoryClientError::Cancelled); }
        if !valid_native_roster_space_id(space_id) { return Err(DirectoryClientError::Decode("native plugin roster space is invalid".into())); }
        let credential = self.credential.as_ref().ok_or(DirectoryClientError::Unauthorized)?;
        let bearer = credential.capability()?;
        let path = format!("/spaces/{}/native-roster", encode_url_component(space_id));
        let response = self.transport.get_accepting_bounded(ctx, &self.url(&path), Some(bearer), "application/json", SPACE_NATIVE_PLUGIN_ROSTER_MAX_BYTES).await.map_err(|error| match error {
            TransportError::Cancelled => DirectoryClientError::Cancelled,
            error => DirectoryClientError::Transport(error),
        })?;
        if ctx.cancel.is_cancelled().await { return Err(DirectoryClientError::Cancelled); }
        match response.status {
            200 => {}
            401 => return Err(DirectoryClientError::Unauthorized),
            status => return Err(DirectoryClientError::Http { status, body: String::new() }),
        }
        if response.body.len() > SPACE_NATIVE_PLUGIN_ROSTER_MAX_BYTES {
            return Err(DirectoryClientError::Decode("native plugin roster answer exceeds its bound".into()));
        }
        let result = SpaceNativePluginRosterV1::decode(&response.body).map_err(|_| DirectoryClientError::Decode("native plugin roster is invalid".into()))?;
        if result.space_id != space_id {
            return Err(DirectoryClientError::Decode("native plugin roster names another space".into()));
        }
        Ok(result)
    }
}

/// 📦️ Verified bytes from one exact authenticated space roster selection.
#[derive(Clone, Debug)]
pub struct VerifiedSpaceNativePluginPackageV1 {
    pub space_id: String,
    pub roster_identity: String,
    pub package: crate::schema::native_plugin_roster::NativePluginPackageV1,
    pub component: Vec<u8>,
    pub descriptor: Vec<u8>,
    pub receipt: Vec<u8>,
}

impl<T: DirectoryTransport> DirectoryClient<T> {
    /// 📥️ Acquires one package only after binding every asset to its current roster and receipt.
    pub async fn acquire_space_native_plugin_package(&self, ctx: &OperationContext, roster: &SpaceNativePluginRosterV1, plugin_id: &str) -> Result<VerifiedSpaceNativePluginPackageV1, DirectoryClientError> {
        if ctx.cancel.is_cancelled().await { return Err(DirectoryClientError::Cancelled); }
        if roster.schema != "semio.hub.space-native-roster/v1" || !valid_native_roster_space_id(&roster.space_id) || !roster.roster.validate() || plugin_id.is_empty() || plugin_id.len() > 256 {
            return Err(DirectoryClientError::Decode("native package selection is invalid".into()));
        }
        let package = roster.roster.packages.iter().find(|p| p.plugin_id == plugin_id).cloned().ok_or_else(|| DirectoryClientError::Decode("native package is absent from roster".into()))?;
        let bearer = self.credential.as_ref().ok_or(DirectoryClientError::Unauthorized)?.capability()?;
        let base = format!("/spaces/{}/native-roster/{}/packages/{}", encode_url_component(&roster.space_id), encode_url_component(&roster.roster.identity), encode_url_component(plugin_id));
        let fetch = async |asset: &str, maximum: usize| -> Result<Vec<u8>, DirectoryClientError> {
            if ctx.cancel.is_cancelled().await { return Err(DirectoryClientError::Cancelled); }
            let response = self.transport.get_accepting_bounded(ctx, &self.url(&format!("{base}/{asset}")), Some(bearer), "application/octet-stream", maximum).await.map_err(|error| match error {
                TransportError::Cancelled => DirectoryClientError::Cancelled,
                error => DirectoryClientError::Transport(error),
            })?;
            if ctx.cancel.is_cancelled().await { return Err(DirectoryClientError::Cancelled); }
            match response.status {
                200 if !response.body.is_empty() && response.body.len() <= maximum => Ok(response.body),
                200 => Err(DirectoryClientError::Decode("native package asset exceeds its bound".into())),
                401 => Err(DirectoryClientError::Unauthorized),
                status => Err(DirectoryClientError::Http { status, body: String::new() }),
            }
        };
        let receipt = fetch("receipt", semio_plugin_component_receipt::COMPONENT_RECEIPT_MAX_BYTES).await?;
        if semio_framework_hash::sha256_hex(&receipt) != package.receipt_sha256 { return Err(DirectoryClientError::Decode("native package receipt digest differs".into())); }
        let claims = semio_plugin_component_receipt::ComponentReceiptV1::decode_canonical(&receipt).map_err(|_| DirectoryClientError::Decode("native package receipt is invalid".into()))?;
        claims.binds(semio_plugin_component_receipt::ComponentProfileV1::Release, &package.plugin_id, &package.package_id, &package.component_sha256, &package.descriptor_sha256)
            .map_err(|_| DirectoryClientError::Decode("native package receipt names another selection".into()))?;
        if claims.wasm_bytes > crate::schema::DOCUMENT_EXECUTION_TARGET_COMPONENT_MAX_BYTES { return Err(DirectoryClientError::Decode("native package component exceeds its bound".into())); }
        let component_max = usize::try_from(claims.wasm_bytes).map_err(|_| DirectoryClientError::Decode("native package component exceeds platform capacity".into()))?;
        let descriptor = fetch("descriptor", crate::schema::DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES as usize).await?;
        if semio_framework_hash::sha256_hex(&descriptor) != package.descriptor_sha256 { return Err(DirectoryClientError::Decode("native package descriptor digest differs".into())); }
        let component = fetch("component", component_max).await?;
        if component.len() as u64 != claims.wasm_bytes || semio_framework_hash::sha256_hex(&component) != package.component_sha256 {
            return Err(DirectoryClientError::Decode("native package component differs from its receipt".into()));
        }
        Ok(VerifiedSpaceNativePluginPackageV1 { space_id: roster.space_id.clone(), roster_identity: roster.roster.identity.clone(), package, component, descriptor, receipt })
    }
}
