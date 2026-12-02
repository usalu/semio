    /// 🛟️ LAW: a typed command that faults or refuses at start ends as a named refusal, never a guest panic. The completion cell carries the authoring payload from `install_authoring_identity` on, so a dropped last alias would hit `original completion alias reached Drop`; the install therefore follows every fallible step (snapshot read issue, presence read, context admission) and is directly followed by the mounting insert, after which the mounted owner retires the alias.
    #[test]
    fn a_typed_command_faulting_at_start_never_drops_a_completion_alias_holding_its_authoring_effect() {
        let source = semio_plugin_test_support::read_module_tree_source(&std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").expect("cargo manifest folder")).join("../../../../🧵️instance/📨️dispatch/🦀️.rs")).expect("the dispatch module tree reads");
        let start = source.rfind("async fn start_typed_command_operation").expect("production typed operation setup");
        let end = source[start..].find("pub fn dispatch_typed").map_or(source.len(), |offset| start + offset);
        let setup = &source[start..end];
        let install = setup.find("completion.install_authoring_identity(").expect("authoring identity install");
        let mount = setup.find("self.tools.tool_operations.insert_admitted(").expect("mounted insert");
        assert!(install < mount, "the install precedes the mount");
        for fallible in ["self.stores.store.snapshot_read()", "self.stores.presence_store.local_read()", ").0.admitted()", "capture_original_view_for("] {
            let at = setup.find(fallible).unwrap_or_else(|| panic!("fallible step {fallible}"));
            assert!(at < install, "{fallible} runs before the completion cell holds its authoring effect");
        }
        let between = &setup[install..mount];
        let install_end = between.find(";\n").expect("install statement end");
        assert_eq!(between[install_end..].matches(")?").count() + between[install_end..].matches("?;").count(), 0, "no fallible step sits between the install and the mounting insert");
    }
