# Native Publication Path Audit

The native publisher derives its publication directory from the absolute Cargo manifest path using `publishedCargoArtifactDirectoryV1` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📤️published/🟦️.ts`. The watcher previously pinned the key for one checkout, so relocating the checkout changes the publisher path while leaving the watcher at the old one. The observer now invokes the publisher resolver and reports the observed receipt path to the watcher.

The source receipt schema contains `builtAtMs` and source paths, but no executable digest. Its freshness check alone does not establish binary identity; the publisher stages verified artifacts together, and the smoke probe starts the server through `repo`. This audit does not claim that a source receipt independently authenticates the executable.

Validation: the focused publication suite passed all eight cases, including two distinct absolute manifest locations and the Windows executable name. The read-only watcher receipt check exited successfully without launching the smoke probe.
