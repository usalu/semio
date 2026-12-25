//! 📦️ Package and manifest nodes: the artifact references, the referenced model, the link pins, the blob references and the manifest of the layout export JSON expansion. See [`super`].

use super::*;

impl TypedJsonCursor {
    /// 🪡 Expands the `BlobRef` node into its output fragments.
    pub(super) fn expand_blob_ref(&mut self, snapshot: &LayoutSnapshot) -> Result<(), String> {
        let blob = match &snapshot.referenced_model.as_ref().ok_or("layout-export-json-reference")?.pin {
            store::LinkPin::Snapshot { blob } => blob,
            _ => return Err("layout-export-json-reference".into()),
        };
        self.push_sequence(vec![
            Self::static_node(b"{\"hash\":"),
            Self::string(StringSource::ReferencedBlobHash),
            Self::static_node(b",\"size\":"),
            Self::scalar(&blob.size)?,
            Self::static_node(b",\"mediaType\":"),
            Self::string(StringSource::ReferencedBlobMediaType),
            Self::static_node(b"}"),
        ]);
        Ok(())
    }

    /// 🪢 Expands the `MissingLinks` node into its output fragments.
    pub(super) fn expand_missing_links(&mut self, index: usize, opened: bool, emitted: bool, snapshot: &LayoutSnapshot) -> Result<(), String> {
        if !opened {
            self.push_sequence(vec![Self::static_node(b"["), TypedJsonNode::MissingLinks { index, opened: true, emitted }]);
        } else if let Some(link) = snapshot.links.get(index) {
            if link.state.as_deref() == Some("missing") {
                self.push_sequence(vec![if emitted { Self::static_node(b",") } else { Self::static_node(b"") }, TypedJsonNode::MissingLink(index), TypedJsonNode::MissingLinks { index: index + 1, opened: true, emitted: true }]);
            } else {
                self.stack.push(TypedJsonNode::MissingLinks { index: index + 1, opened: true, emitted });
            }
        } else {
            self.stack.push(Self::static_node(b"]"));
        }
        Ok(())
    }

    /// 🪵 Expands the `ManifestLink` node into its output fragments.
    pub(super) fn expand_manifest_link(&mut self, index: usize, snapshot: &LayoutSnapshot, entry: Option<AssetEntry>) -> Result<(), String> {
        let link = snapshot.links.get(index).ok_or("layout-export-json-index")?;
        let previewed = link.proxy_data_url.as_deref().is_some_and(|url| !url.is_empty());
        if entry.is_none() && (!link.artifact_ref.is_empty() || link.hash.starts_with("blake3:") && !previewed) && link.state.as_deref() != Some("missing") {
            return Err(PACKAGE_ORIGINAL_SOURCE_UNAVAILABLE.into());
        }
        let (hash, member) = if let Some(entry) = entry {
            let name = entry.member_name();
            let name = std::str::from_utf8(&name).map_err(|_| "layout-export-package-member-name")?;
            let digest = name.strip_prefix("assets/").ok_or("layout-export-package-member-name")?;
            (Self::owned_string(format!("sha256:{digest}")), Self::owned_string(name.into()))
        } else {
            (Self::optional_string(!link.hash.is_empty(), StringSource::LinkHash(index)), Self::static_node(b"null"))
        };
        self.push_sequence(vec![
            Self::static_node(b"{\"id\":"),
            Self::string(StringSource::LinkId(index)),
            Self::static_node(b",\"path\":"),
            Self::string(StringSource::LinkPath(index)),
            Self::static_node(b",\"hash\":"),
            hash,
            Self::static_node(b",\"member\":"),
            member,
            Self::static_node(b",\"state\":"),
            Self::optional_string(link.state.is_some(), StringSource::LinkState(index)),
            Self::static_node(b",\"missing\":"),
            Self::scalar(&(entry.is_none() && link.state.as_deref() == Some("missing")))?,
            Self::static_node(b"}"),
        ]);
        Ok(())
    }
}
