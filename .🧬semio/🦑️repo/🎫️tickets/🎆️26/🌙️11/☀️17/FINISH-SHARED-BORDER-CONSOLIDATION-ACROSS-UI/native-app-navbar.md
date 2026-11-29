# Native app navbar and utility rail

The WGPU runtime compiles the navbar and utility painters from shell-view-chrome. Shell-view-panels invokes the retained utility painter used by the live renderer.

The navbar uses one border plan for the app controls, panel tabs, fullscreen and mobile drawer. The Editor/Viewer switch supplies both hit targets at 375 px and 1440 px when the plugin declares both surfaces. A lone role has a passive label. The example picker follows its label width up to 12 rem. Utility controls touch the rail toggle and their neighbors, with one border per seam. Explicit utility separators retain their space.

The combined native Cargo run passed all 134 tests. Shell-tests-chrome-5 passed 63 tests and shell-tests-windows-1 passed 71. Coverage includes adjacent navbar and utility edges, the example picker width, both role switch viewports, and mobile drawer flattening. The Git whitespace check passed for all nine changed Rust and fixture files.

The managed run advanced intermittently under host memory pressure and reported 676 local cache hits and 125 local compilations. The user-approved fallback used the pinned native Cargo, the repository-rendered prototype profile, and two jobs. Managed reclamation interrupted the first attempts by removing a build fingerprint and later the registry. The successful run used isolated build, target and Cargo home paths with lockfile-pinned dependencies.

Building the test crates exposed stale imports in shell-window-actions and shell-pointer and two outdated PluginManifest label initializers in the shared fixtures. The imports now use the existing native file-open and keybinding route types. The fixture initializers use LocalizedLabel, and the mobile dock fixture lists the same anchor tabs as the desktop fixture.

The private fallback cache and its temporary APFS clone were removed after verification. Shared caches remained available to the other builds.
