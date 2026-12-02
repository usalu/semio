# Fresh Component Compiler Origin

Release component driver verifies and retains a managed checkout snapshot, maps pass manifests into it and starts the compiler with that source root as cwd. The component-pass retention context records that cwd as the actual compilation workspace, while compiler artifact messages name manifests there. The former live-root comparison therefore rejected the actual release compiler output.

The component matcher now validates the retained origin mode and the exact receipt cwd and manifest; release origins must be managed snapshots of the authority workspace and prototype origins must be that live workspace. It derives the selected manifest under that verified root, requires physical containment and matches the complete compiler manifest path. The regression test exercises both modes and rejects a live release origin, changed cwd, traversal and a foreign snapshot receipt.

The focused repository test passed (one test, seven assertions), including a release-mode live origin and a mismatched receipt manifest. Checkout snapshot capture and fleet offload were disabled for that invocation. No Rust build or typecheck was run.
