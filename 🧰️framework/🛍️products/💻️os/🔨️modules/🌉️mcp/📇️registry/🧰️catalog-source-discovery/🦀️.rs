//! 🧰️ Catalog source discovery of the capabilities crate: Gateway capability declarations and the core catalog.

use semio_os_kernel::native_catalog::{configured_native_catalog_v1, load_native_catalog_v1};
use std::path::{Path, PathBuf};
use crate::core_capabilities::core_tool_capabilities;
use semio_os_mcp_catalog::catalog::CatalogSource;
use semio_os_mcp_catalog::plugin_paths_and_descriptor::find_repo_root;
use semio_os_mcp_catalog::registry::RegistryDiscovery;

//#region 🔖️DiscoverCatalogSource

/// 🗂️ Builds the live gateway's `CatalogSource` — `gateway` is always `crate::core_tool_capabilities()` [Design notes](README.md#source-notes-12).
pub fn discover_catalog_source(root: Option<&Path>) -> CatalogSource {
    let configured = std::env::var_os("SEMIO_PLUGIN_CATALOG").map(|root| {
        let root = PathBuf::from(root);
        assert!(root.is_absolute(), "Configured MCP catalog path must be absolute");
        root.canonicalize().expect("Configured MCP catalog root is unavailable")
    });
    let catalog = match configured.as_deref() {
        Some(root) => load_native_catalog_v1(Some(root)),
        None => configured_native_catalog_v1(),
    }.expect("Configured MCP native catalog refused");
    let resolved_root = root.map(Path::to_path_buf).or_else(|| find_repo_root().ok());
    let descriptors = match resolved_root {
        Some(resolved) if resolved.is_dir() => {
            let resolved = if configured.is_some() {
                resolved.canonicalize().expect("Configured MCP discovery root is unavailable")
            } else {
                resolved
            };
            let discovery = RegistryDiscovery::scan(resolved, &catalog).expect("Configured MCP package ownership refused");
            if let Some(catalog_root) = configured {
                let proof = serde_json::json!({
                    "version": 1,
                    "pid": std::process::id(),
                    "sourceRoot": discovery.root,
                    "catalogRoot": catalog_root,
                    "requested": discovery.descriptor_paths.len(),
                    "loaded": discovery.descriptors.len(),
                    "refused": discovery.diagnostics().len(),
                });
                eprintln!("[semio-os-mcp] native-discovery {proof}");
            }
            for diagnostic in discovery.diagnostics() {
                eprintln!("[mcp registry] {diagnostic}");
            }
            discovery.descriptors
        }
        Some(resolved) => {
            eprintln!("[mcp registry] discovery root {} is not a directory — serving gateway-only capabilities", resolved.display());
            Vec::new()
        }
        None => {
            eprintln!("[mcp registry] could not locate a repo/space root — serving gateway-only capabilities");
            Vec::new()
        }
    };
    CatalogSource { descriptors, os_commands: Vec::new(), shell: Vec::new(), gateway: core_tool_capabilities() }
}

//#endregion 🔖️DiscoverCatalogSource
