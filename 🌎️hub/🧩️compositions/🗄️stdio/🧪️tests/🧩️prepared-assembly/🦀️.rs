    use super::*;

    fn descriptor(plugin: Plugin<StdioApps>) -> Vec<u8> {
        let runtime = semio_plugin::plugin_runtime::PluginRuntime::<StdioApps>::new(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).unwrap();
        semio_plugin::plugin_runtime::install_plugin_bundle_result(&runtime, Ok(plugin));
        semio_framework_async::poll::resolve_ready(semio_plugin::describe::describe_plugin(&runtime))
    }

    #[test]
    fn prepared_guest_matches_the_full_authoring_descriptor() {
        let registry = semio_hub_stdio_catalog::selected_registry().unwrap();
        let plan = semio_s_plugin_stdio::AssemblyPlan::new(&registry, semio_s_plugin_stdio::AssemblyOwner { plugin_id: "stdio", package_id: semio_hub_stdio_catalog::component_package_id().unwrap(), package_version: env!("CARGO_PKG_VERSION") }).unwrap();
        let catalog = semio_hub_stdio_catalog::artifact_catalog_contribution(plan.assemblies()).unwrap();
        let full = build(plan, None, catalog).unwrap();
        assert_eq!(descriptor(plugin().unwrap()), descriptor(full));
    }
