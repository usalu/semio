//! 🌐️ Source-qualified native Hub owner tenure and manual suppression.
use std::collections::{BTreeMap, BTreeSet};
use semio_renderer_wgpu_program_bridge::ProgramBridgeEntry;
use semio_os_kernel::os_directory::schema::native_plugin_roster::NativePluginPackageV1;

/// 🌐️ One exact Hub authority and space.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NativeHubPluginSource { pub hub_origin: String, pub space_id: String }

#[derive(Clone)]
struct OwnedNativeHubPlugin { source: NativeHubPluginSource, package: NativePluginPackageV1, entry: ProgramBridgeEntry }

/// 📇️ Successful Hub mounts and source-qualified explicit retirements.
#[derive(Clone, Default)]
pub struct NativeHubPluginOwnership {
    owners: BTreeMap<String, OwnedNativeHubPlugin>,
    suppressed: BTreeSet<(NativeHubPluginSource, String)>,
}

impl NativeHubPluginOwnership {
    /// 📌️ Records the exact newly published entry when its package claims agree.
    pub fn record_mount(&mut self, source: NativeHubPluginSource, package: NativePluginPackageV1, entry: ProgramBridgeEntry) -> bool {
        if entry.plugin_id != package.plugin_id || entry.manifest.plugin_id != package.plugin_id || entry.manifest.version != package.version || entry.package_id.as_deref() != Some(package.package_id.as_str())
            || entry.component_sha256.as_deref() != Some(package.component_sha256.as_str()) { return false; }
        self.owners.insert(entry.plugin_id.clone(), OwnedNativeHubPlugin { source, package, entry });
        true
    }

    /// 🔎️ Returns the package only for its source and exact resident tenure.
    pub fn resident_package(&self, source: &NativeHubPluginSource, entry: &ProgramBridgeEntry) -> Option<&NativePluginPackageV1> {
        self.owners.get(&entry.plugin_id).filter(|owned| &owned.source == source && owned.entry.same_native_identity(entry)).map(|owned| &owned.package)
    }

    /// 🌐️ Returns the source only for the exact resident tenure.
    pub fn resident_source(&self, entry: &ProgramBridgeEntry) -> Option<&NativeHubPluginSource> {
        self.owners.get(&entry.plugin_id).filter(|owned| owned.entry.same_native_identity(entry)).map(|owned| &owned.source)
    }

    /// 🪪️ Checks both the source and exact resident identity.
    pub fn owner_is(&self, source: &NativeHubPluginSource, entry: &ProgramBridgeEntry) -> bool {
        self.resident_package(source, entry).is_some()
    }

    /// 🛑️ Suppresses a source's plugin across catalogue generations.
    pub fn suppress(&mut self, source: &NativeHubPluginSource, plugin_id: &str) { self.suppressed.insert((source.clone(), plugin_id.to_owned())); }

    /// ♻️ Restores only the given source's plugin.
    pub fn restore(&mut self, source: &NativeHubPluginSource, plugin_id: &str) { self.suppressed.remove(&(source.clone(), plugin_id.to_owned())); }

    /// 📋️ Returns only suppressions belonging to this source.
    pub fn suppressed_ids(&self, source: &NativeHubPluginSource) -> BTreeSet<String> {
        self.suppressed.iter().filter(|(candidate, _)| candidate == source).map(|(_, id)| id.clone()).collect()
    }

    /// 🗑️ Removes a known owner only when the exact resident still belongs to the source.
    pub fn retire(&mut self, source: &NativeHubPluginSource, entry: &ProgramBridgeEntry) -> bool {
        if !self.owner_is(source, entry) { return false; }
        self.owners.remove(&entry.plugin_id);
        true
    }

    /// 🧹️ Drops claims for entries no longer present, retaining source suppressions.
    pub fn prune(&mut self, residents: &[ProgramBridgeEntry]) {
        self.owners.retain(|_, owned| residents.iter().any(|entry| entry.plugin_id == owned.entry.plugin_id && entry.same_native_identity(&owned.entry)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry() -> ProgramBridgeEntry {
        let manifest = serde_json::from_value(serde_json::json!({"pluginId":"stdio-video","version":"1.0.0","label":{"native":{"en":"Video","de":"Video"},"reuse":{"en":"Video","de":"Video"}},"apps":[],"examples":[]})).unwrap();
        ProgramBridgeEntry::from_wasm("stdio-video".into(), Some("semio:stdio-video".into()), Some("a".repeat(64)), "fixture.wasm".into(), manifest).unwrap()
    }
    fn package() -> NativePluginPackageV1 {
        NativePluginPackageV1 { plugin_id:"stdio-video".into(),package_id:"semio:stdio-video".into(),version:"1.0.0".into(),component_sha256:"a".repeat(64),descriptor_sha256:"b".repeat(64),receipt_sha256:"c".repeat(64),dependencies:vec![],tags:vec!["video".into()] }
    }
    #[test]
    fn exact_tenure_and_source_qualified_suppression() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let a=NativeHubPluginSource { hub_origin:"https://one".into(),space_id:"a".into() };
        let b=NativeHubPluginSource { hub_origin:"https://one".into(),space_id:"b".into() };
        let old=entry(); let same=old.clone(); let replaced=entry();
        let mut ownership=NativeHubPluginOwnership::default();
        let mut wrong = package(); wrong.version = "2.0.0".into();
        assert!(!ownership.record_mount(a.clone(),wrong,old.clone()));
        assert!(ownership.record_mount(a.clone(),package(),old.clone()));
        for row in cases.as_array().unwrap() {
            let source=if row["source"]=="a" { &a } else { &b };
            let candidate=if row["entry"]=="same" { &same } else { &replaced };
            assert_eq!(ownership.owner_is(source,candidate),row["owned"].as_bool().unwrap());
        }
        assert_eq!(ownership.resident_source(&same), Some(&a));
        assert_eq!(ownership.resident_source(&replaced), None);
        let staged = ownership.clone();
        assert_eq!(staged.resident_source(&same), Some(&a));
        ownership.suppress(&a,"stdio-video");
        assert!(ownership.suppressed_ids(&a).contains("stdio-video"));
        assert!(ownership.suppressed_ids(&b).is_empty());
        assert!(!ownership.retire(&b,&same));
        ownership.prune(&[replaced.clone()]);
        assert!(!ownership.owner_is(&a,&same));
        assert_eq!(ownership.resident_source(&same), None);
        assert_eq!(staged.resident_source(&same), Some(&a));
        assert!(ownership.suppressed_ids(&a).contains("stdio-video"));
        assert!(ownership.record_mount(b.clone(),package(),replaced.clone()));
        assert_eq!(ownership.resident_source(&replaced), Some(&b));
        assert_eq!(ownership.resident_source(&same), None);
        ownership.restore(&b,"stdio-video");
        assert!(ownership.suppressed_ids(&a).contains("stdio-video"));
        assert!(ownership.retire(&b,&replaced));
        ownership.restore(&a,"stdio-video");
        assert!(ownership.suppressed_ids(&a).is_empty());
    }
}
