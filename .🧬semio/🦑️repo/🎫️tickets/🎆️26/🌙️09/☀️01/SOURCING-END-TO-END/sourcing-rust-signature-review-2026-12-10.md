# Sourcing Rust Signature Review

Read-only source review after the clipboard fault-code inference error was corrected. No additional concrete compiler issue identified. No build was run.

- Fault::new takes Into<FaultCode> and Into<String>; direct string literals and the borrowed message are valid at this call site.
- Both Grid carrier-budget constants are public through semio_plugin; semio-plugin-window-transient compiles the window source declaring PAGED_TEXT_CARRIER_LEAF_BYTES. Grid rendering calls match current domain helper and scene surface signatures.
- Grid tests are mounted in the editor window test target, whose package declares serde_json, semio_ui_contract_values, and async test macros. The root artifact reexports the Grid helper and schema curated_count.
- Clipboard tests are mounted in the editor action test target; the root artifact exports mutations::delete_curated_item and the mutation is PartialEq. The test packet, selection and closure types match the current snapshot and error definitions.
- Pool and Curated BTreeMap lookups and cached sort keys match the current borrowed key and owned return types.

This audit does not replace compilation, test execution, or a fresh source capture; other transitive or concurrently introduced errors remain possible.
