# Native group unload catalogue cost

`Shell/.../🧩️plugins-chat/🦀️.rs` lines 1243–1306 enters the same detached catalogue stage for load, reload and unload. For every current native Store record, including unrelated tags, lines 1293–1294 run `prepare_native_extension` and then compile/import preflight through `preflight_native_component`. This delays unload even though no replacement is mounted.

The existing `ProgramBridge/.../🧰️native-extension-store/🦀️.rs:393–422` preparation already validates exact immutable generation and current record, package manifest, semantic descriptor and receipt, component bytes/digest and capabilities, returning the manifest-bearing `ProgramBridgeEntry` without compiler preflight. It supplies the existing selection and full dependency graph. Ordinary `load_wasm_plugins` (`🧰️document-render-plugin-install-and-native-loading/🦀️.rs:644–655`) reads runtime metadata and descriptors and creates entries without compiling. Brokered entries retain generation authority.

Narrow owner-side change: skip only `preflight_native_component` in the initial Store loop when `unloading` is true; preserve every record's evidence validation, failures and metadata, the exact full-roster Store guard and synchronous registration retirement at publication, and broker lease acceptance. Keep preflight for load and reload. The later mounting preflight loop has zero candidates on unload. A corrupt generation must remain a failure rather than supply tags or dependencies; roster changes and lease withdrawal must continue to refuse settlement.

Suggested laws: unload with a valid unrelated or selected component whose compilation deliberately fails still plans/withdraws using verified metadata; load/reload still refuse that component; malformed receipt or changed Store roster remains refused/deferred; protected dependent and dormant prerequisite closure remain retained. Extend the existing `🧪️native-group-catalog.json` / native catalogue tests and retirement cases with a mocked or counted preflight, and exercise the real owner where supported.

Read-only source inspection; no build or runtime changes.
