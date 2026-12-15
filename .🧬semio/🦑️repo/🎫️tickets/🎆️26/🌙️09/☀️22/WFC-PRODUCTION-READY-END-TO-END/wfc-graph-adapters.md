# WFC Graph App Dispatch Units

Four app units under 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps isolate the WFC 2D and 3D editor and viewer PluginApp dispatches, following the CAD unit and using the existing aggregate artifact crates. Each retains the default Vcs member type. The parent lane owns workspace registration, composition rewiring, and locks.

The ticket Bun fixture failed for all four missing manifests before implementation and then passed 4 cases with 24 assertions, using Bun TOML parsing. This checks package wiring and source declarations only; no native compilation or component link has run.

The 2D and 3D registration units now also move their artifact declarations and editor-then-viewer mutation-roster calls into their own non-generic compilation units over the shared WfcApps fleet. The fixture failed for the missing units and missing roster calls before implementation, then passed all 6 cases and 42 assertions. The Ready type is re-exported by semio_plugin::app. No native build has run in this lane.
