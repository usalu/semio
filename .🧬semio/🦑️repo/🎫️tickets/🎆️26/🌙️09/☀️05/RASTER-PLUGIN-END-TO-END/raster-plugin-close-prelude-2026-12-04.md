# Raster Plugin App Closure Prelude

The managed Wasm build failed in both Raster fleet app crates because the captured `PluginApp` default method references `semio_framework_value`, which was missing from the documented `plugin_app_close_prelude`. Both apps already import this prelude, and the plugin package already declares that internal dependency. The prelude now reexports it, consistent with the other macro closure vocabulary.

A structural check confirmed the declared dependency, prelude export, and both consumer imports. No heavy build was run; the authoritative Wasm rebuild remains necessary to verify compilation.
