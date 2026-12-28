//! 📇️ Projection of native artifacts retained by a verified catalogue.

use super::*;

use semio_os_directory_schema::native_plugin_roster::{NativePluginDependencyV1 as NativeDependency, NativePluginPackageV1 as NativePackage, NativePluginRosterV1 as NativeRoster};

impl VerifiedTrustedCatalog {
    /// 📇️ Serializes native identities only; the roster is not an authorization grant.
    pub fn native_roster_json(&self) -> Vec<u8> {
        let roster = self.native_roster();
        let packages: Vec<_> = roster.packages.iter().map(|p| serde_json::json!({
            "pluginId": p.plugin_id, "packageId": p.package_id, "version": p.version,
            "componentSha256": p.component_sha256, "descriptorSha256": p.descriptor_sha256, "receiptSha256": p.receipt_sha256,
            "dependencies": p.dependencies.iter().map(|d| serde_json::json!({ "pluginId": d.plugin_id, "version": d.version })).collect::<Vec<_>>(),
            "tags": p.tags,
        })).collect();
        serde_json::to_vec(&serde_json::json!({ "identity": roster.identity, "packages": packages })).expect("native roster JSON")
    }

    fn native_roster(&self) -> NativeRoster {
        NativeRoster::new(self.packages.iter().map(|package| NativePackage {
            plugin_id: package.plugin_id.clone(),
            package_id: package.package.package.0.clone(),
            version: package.version.clone(),
            component_sha256: hex_lower(&package.component_sha256),
            descriptor_sha256: hex_lower(&package.descriptor_sha256),
            receipt_sha256: hex_lower(&Sha256::digest(&package.receipt.encode_canonical())),
            dependencies: package.descriptor.manifest.dependencies.iter().map(|dependency| NativeDependency { plugin_id: dependency.plugin_id.clone(), version: dependency.version.to_string() }).collect(),
            tags: package.descriptor.manifest.tags.clone(),
        }).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Vec<NativePackage>, String) {
        let value: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let string = |v: &serde_json::Value, key: &str| v[key].as_str().unwrap().to_owned();
        let packages = value["packages"].as_array().unwrap().iter().map(|p| NativePackage {
            plugin_id: string(p, "pluginId"), package_id: string(p, "packageId"), version: string(p, "version"),
            component_sha256: string(p, "componentSha256"), descriptor_sha256: string(p, "descriptorSha256"), receipt_sha256: string(p, "receiptSha256"),
            dependencies: p["dependencies"].as_array().unwrap().iter().map(|d| NativeDependency { plugin_id: string(d, "pluginId"), version: string(d, "version") }).collect(),
            tags: p["tags"].as_array().unwrap().iter().map(|t| t.as_str().unwrap().to_owned()).collect(),
        }).collect();
        (packages, string(&value, "identity"))
    }

    #[test]
    fn native_roster_matches_the_neutral_fixture_and_binds_every_field() {
        let (packages, expected) = fixture();
        let roster = NativeRoster::new(packages.clone());
        assert_eq!(roster.identity, expected);
        let mut reordered = packages.clone();
        reordered.reverse();
        reordered[1].tags.reverse();
        assert_eq!(NativeRoster::new(reordered), roster);
        for field in 0..10 {
            let mut changed = packages.clone();
            let package = &mut changed[0];
            match field {
                0 => package.plugin_id.push('x'), 1 => package.package_id.push('x'), 2 => package.version.push('x'),
                3 => package.component_sha256.push('x'), 4 => package.descriptor_sha256.push('x'), 5 => package.receipt_sha256.push('x'),
                6 => package.dependencies[0].plugin_id.push('x'), 7 => package.dependencies[0].version.push('x'),
                8 => package.tags[0].push('x'), _ => { changed.pop(); },
            }
            assert_ne!(NativeRoster::new(changed).identity, expected, "field {field}");
        }
    }
}
