#[doc(hidden)]
#[macro_export]
macro_rules! __semio_plugin_descriptor_fresh_test {
    ($describe:path) => {
        #[cfg(test)]
        #[test]
        fn descriptor_is_fresh() {
            let mut original_caller=$crate::app::OriginalFixtureCaller::admit().expect("original descriptor caller");let mut cx=original_caller.context();
            __semio_install_plugin_bundle();
            let plugin_id = __SEMIO_PLUGIN_RUNTIME.with(|runtime| ::semio_framework_async::poll::resolve_ready($crate::plugin_runtime::plugin_manifest(runtime))).plugin_id;
            let assembled = __SEMIO_PLUGIN_RUNTIME.with(|runtime| ::semio_framework_async::poll::resolve_ready($describe(runtime)));
            if let Some(directory) = std::env::var_os("SEMIO_DESCRIBE_EMIT_DIR") {
                $crate::describe::emit_semantic_descriptor_pair(&std::path::Path::new(&directory).join(&plugin_id), &assembled).expect("emit the assembled semantic descriptor pair");
            }
            $crate::plugin_runtime::extension_dispose_cold(&mut cx).expect("original descriptor caller retires any installed extension");
            assert!($crate::plugin_runtime::extension_terminal_is_empty());
            __SEMIO_PLUGIN_RUNTIME.with(|runtime| $crate::plugin_runtime::dispose_plugin_bundle_cold(runtime, &mut cx)).expect("original descriptor caller retires the installed native definitions");
            let expected_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🛂️.descriptor.semio");
            const DESCRIPTOR_MIGRATED_PLUGINS: &[&str] = &["note", "sequence", "vcs", "forms", "sourcing", "dag", "mathematical", "writer", "reasoning", "animate", "draw", "energy", "layout", "stdio-cad"];
            match std::fs::read(expected_path) {
                Ok(expected) => {
                    if let Some(fault) = $crate::describe::descriptor_freshness_fault(&assembled, &expected) {
                        panic!("{expected_path}: {fault} — run `repo run workspace:components describe <plugin-id>` (📓️design-abi.md §3) and commit the refreshed 🛂️.descriptor.semio + 🔣️.json");
                    }
                }
                Err(_) => {
                    assert!(!DESCRIPTOR_MIGRATED_PLUGINS.contains(&plugin_id.as_str()), "{expected_path} is missing but {plugin_id:?} is listed in DESCRIPTOR_MIGRATED_PLUGINS — run `repo run workspace:components describe <plugin-id>` and commit 🛂️.descriptor.semio + 🔣️.json");
                }
            }
            if plugin_id == "stdio-cad" {
                let json_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🔣️.json");
                let committed_json = std::fs::read(json_path).unwrap_or_else(|error| panic!("{json_path}: committed descriptor JSON is unreadable: {error}"));
                if let Some(fault) = $crate::describe::descriptor_json_freshness_fault(&assembled, &committed_json) {
                    panic!("{json_path}: {fault} — run `repo run workspace:components describe <plugin-id>` and commit the refreshed descriptor pair");
                }
            }
            let fuel=cx.fuel_remaining();drop(cx);original_caller.retire(fuel).expect("original descriptor source close");
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __semio_extension_descriptor_fresh_test {
    () => {
        #[cfg(test)]
        #[semio_framework_async_macros::async_test]
        async fn descriptor_is_fresh() {
            let mut original_caller=$crate::app::OriginalFixtureCaller::admit().expect("original extension descriptor caller");let mut cx=original_caller.context();
            __semio_install_extension_bundle();
            let extension_id = $crate::plugin_runtime::extension_manifest().await.extension_id;
            let assembled = $crate::describe::describe_extension().await;
            if let Some(directory) = std::env::var_os("SEMIO_DESCRIBE_EMIT_DIR") {
                $crate::describe::emit_semantic_descriptor_pair(&std::path::Path::new(&directory).join(&extension_id), &assembled).expect("emit the assembled semantic descriptor pair");
            }
            $crate::plugin_runtime::extension_dispose_cold(&mut cx).expect("original descriptor caller retires the installed extension");
            let expected_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🛂️.descriptor.semio");
            const DESCRIPTOR_MIGRATED_EXTENSIONS: &[&str] = &[];
            match std::fs::read(expected_path) {
                Ok(expected) => {
                    if let Some(fault) = $crate::describe::descriptor_freshness_fault(&assembled, &expected) {
                        panic!("{expected_path}: {fault} — run `repo run workspace:components describe <plugin-id>` (📓️design-abi.md §3) and commit the refreshed 🛂️.descriptor.semio + 🔣️.json");
                    }
                }
                Err(_) => {
                    assert!(!DESCRIPTOR_MIGRATED_EXTENSIONS.contains(&extension_id.as_str()), "{expected_path} is missing but {extension_id:?} is listed in DESCRIPTOR_MIGRATED_EXTENSIONS — run `repo run workspace:components describe <plugin-id>` and commit 🛂️.descriptor.semio + 🔣️.json");
                }
            }
            let fuel=cx.fuel_remaining();drop(cx);original_caller.retire(fuel).expect("original descriptor source close");
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __semio_subset_owning_conformance_tests {
    ($composition:ty) => {
        #[cfg(test)]
        mod conformance {
            use super::*;

            #[semio_framework_async_macros::async_test]
            async fn subset_macro_owning_dialect_matches_spec() {
                assert_eq!(SUBSET_DIALECT, <$composition as $crate::ArtifactComposition>::WRITES);
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __semio_subset_derived_conformance_tests {
    ($validator:ty) => {
        #[cfg(test)]
        mod conformance {
            use super::*;

            #[semio_framework_async_macros::async_test]
            async fn subset_macro_derived_dialect_is_non_any() {
                assert_ne!(SUBSET_DIALECT.subset, $crate::SubsetId::ANY);
            }

            #[semio_framework_async_macros::async_test]
            async fn subset_macro_derived_validator_registers() {
                register().await;
                let registered = semio_os_kernel::io::list_registered_subset_validator_dialects().await.expect("registered subset observation");
                assert_eq!(registered.iter().filter(|dialect| **dialect == SUBSET_DIALECT).count(), 1);
                let payload = $crate::io::IoPayload::Text(String::new());
                let _ = <$validator as $crate::io::SubsetValidator>::validate(&payload).await;
            }
        }
    };
}
