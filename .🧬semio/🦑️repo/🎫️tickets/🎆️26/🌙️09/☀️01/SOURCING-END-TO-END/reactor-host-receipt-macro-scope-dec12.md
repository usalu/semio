# Reactor host receipt macro scope

PluginApp is closed by downstream crates through dyn_enum_close. Its captured signatures used raw semio_plugin_job paths for HostReceipt and HostProgress, causing E0433 in clients that do not directly depend on that crate. The trait owner now explicitly reexports both canonical types and uses crate-qualified signatures. The dispatch macro’s hygienic_crate_paths transforms these into $crate paths for the trait owner during downstream expansion. No app dependency or compatibility type was added.

The actual downstream Host Wasm check is the intended integration regression and is owned by React. No heavy build was run here.
