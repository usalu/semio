# Declaration view window-transient dependency

Run 270 reported unresolved semio_plugin_window_transient in decl-views. The live decl-views manifest already declares semio-plugin-window-transient at ../../../../🪟️window/📦️packages/🦀️rust, and the provider package publicly mounts window_transient containing WindowTransientSnapshot. The root Cargo.lock currently lists the same dependency under semio-plugin-decl-views. No manifest or lock edit was needed.

The provider manifest has no direct decl-views dependency. A read-only recursive traversal of 382 local path/workspace manifest edges found no return edge to decl-views; 37 non-path or unresolved workspace edges were outside that lightweight scan. Scoped repo limits reported zero over and existing near warnings. This does not replace the coordinated native rebuild against current source.
