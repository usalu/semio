//! 📦️ Separates compact icon request settings from paged inline GLB source custody.

use std::{borrow::Cow, sync::Arc};
use infinite_world::world::{RetainedSource, WORLD_ASSET_RESPONSE_BYTE_CAPACITY};

use crate::asset::{IconExportAssetFault, IconExportAssetRequest};

pub(super) const REQUEST_BYTE_CAPACITY: usize = 16 * 1024;
const INLINE_SOURCE_BYTE_CAPACITY: usize = WORLD_ASSET_RESPONSE_BYTE_CAPACITY.div_ceil(3) * 4 + 256;
const INLINE_HANDLE: &str = "asset:inline:mesh:icon-render-subject";

#[derive(serde::Deserialize)]
struct IconAssetUrl<'a> {
    #[serde(borrow, rename = "assetUrl")]
    url: Option<Cow<'a, str>>,
    #[serde(default)]
    sources: Option<serde::de::IgnoredAny>,
}

pub struct IconExportAssetInput {
    settings: String,
    url: String,
    source: Option<RetainedSource>,
}

impl IconExportAssetInput {
    /// 📥️ Keeps ordinary URLs bounded and moves inline bytes to the paged transport owner.
    pub fn from_request(request: Arc<String>) -> Result<Self, String> {
        if request.len() > REQUEST_BYTE_CAPACITY + INLINE_SOURCE_BYTE_CAPACITY {
            return Err("icon request exceeded its settings and source budgets".into());
        }
        let IconAssetUrl { url, sources } = serde_json::from_str(request.as_str()).map_err(|error| error.to_string())?;
        if sources.is_some() { return Err("native icon assemblies are not yet supported".into()) }
        let url = url.ok_or("icon export asset URL was missing")?;
        let (settings, url, source) = if !url.starts_with("data:") {
            if request.len() > REQUEST_BYTE_CAPACITY {
                return Err("icon request settings exceeded their byte budget".into());
            }
            (request.as_str().to_owned(), crate::mesh_assets::mesh_asset_transport_url(&url), None)
        } else {
            if url.len() > INLINE_SOURCE_BYTE_CAPACITY {
                return Err("icon asset exceeded its inline source budget".into());
            }
            let (settings, source) = match url {
                Cow::Borrowed(url) => {
                    let start = (url.as_ptr() as usize).checked_sub(request.as_ptr() as usize).ok_or("icon asset source was outside its request")?;
                    let end = start.checked_add(url.len()).filter(|&end| end <= request.len()).ok_or("icon asset source was outside its request")?;
                    if request.len() - url.len() + INLINE_HANDLE.len() > REQUEST_BYTE_CAPACITY {
                        return Err("icon request settings exceeded their byte budget".into());
                    }
                    let settings = format!("{}{INLINE_HANDLE}{}", &request[..start], &request[end..]);
                    (settings, RetainedSource::from_backing(request, start..end, INLINE_SOURCE_BYTE_CAPACITY).map_err(|_| "icon asset source was outside its request")?)
                }
                Cow::Owned(url) => {
                    let mut settings: serde_json::Value = serde_json::from_str(&request).map_err(|error| error.to_string())?;
                    settings["assetUrl"] = serde_json::Value::String(INLINE_HANDLE.into());
                    (settings.to_string(), RetainedSource::new(url, INLINE_SOURCE_BYTE_CAPACITY).map_err(|_| "icon asset exceeded its inline source budget")?)
                }
            };
            (settings, INLINE_HANDLE.to_owned(), Some(source))
        };
        if settings.len() > REQUEST_BYTE_CAPACITY {
            return Err("icon request settings exceeded their byte budget".into());
        }
        Ok(Self { settings, url, source })
    }

    pub fn settings(&self) -> &str {
        &self.settings
    }

    pub fn into_settings(self) -> String {
        self.settings
    }

    /// 📡️ Starts an independent paged request against this exact asset.
    pub fn open(&self) -> Result<IconExportAssetRequest, IconExportAssetFault> {
        match &self.source {
            Some(source) => IconExportAssetRequest::new_inline(&self.url, source.clone()),
            None => IconExportAssetRequest::new(&self.url),
        }
    }
}
