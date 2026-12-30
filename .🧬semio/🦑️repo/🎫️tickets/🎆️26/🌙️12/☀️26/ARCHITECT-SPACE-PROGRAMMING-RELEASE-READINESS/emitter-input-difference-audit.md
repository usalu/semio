# Descriptor emitter freshness comparison

The live emitter singleton's retained compilation index and receipt refer to source cut 202ae2720ab6; the retained artifact directory /Users/ueli/.l/3f08/x/p-16c1dec9/m/published/6f60e5f22d8ff668d81f/release contains the executable and artifact marker. Comparing the receipt's SHA-256 authored inputs against new cut 2783834afdb8 found five changed compiler-recorded source files:

- 🧰️framework/🔨️modules/⏱️trace/🛰️operations-and-trace/🦀️.rs: checked operation-id increments and slot allocation.
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🗜️codec/📚️archive-and-pack-codecs/🦀️.rs: document pair extent check.
- 🧰️framework/🔨️modules/🎠️kernel/🦀️.rs: typed document purpose added to the kernel model.
- 🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🎠️kernel/🦀️.rs: corresponding JSON representation.
- 🧰️framework/📦️packages/🦀️rust/🦀️.rs: TypedDocumentPurpose re-export.

These are actual source inputs of the retained emitter compiler receipt, independently sufficient to make it stale. The retained resolver lock blob and the new cut root Cargo.lock differ in one package block: semio-plugin-instance-typed-ops gains semio-framework-actor. The repo's real cargoLockRootsV1 and projectCargoLockClosureV1, run against the retained blob and new lock with the emitter manifest/receipt args, report root semio-plugin-describe and distinct digests b3abe6add36f935c01120ae4b439b6bef58a1a2b61ba8ab287860b49e7e54494 and 6d3aed6df2add2247e7c12b2b24e41cbaa4b62bd7955d7dd5cfd1fd7205b8fad (light receipt 20261228T064638992Z-9371-66m8c2). Conservative lock traversal reaches typed-ops from describe through os-kernel, store, draw model and plugin; typed-ops is not in the retained actual compiler unit list. Thus the lock difference affects the implemented conservative projection, while the other five changes are real compiler source changes. The six-file freshness message from 20261228T063824622Z-89559-3udf5d is consistent with those findings. No emitter was run or mutated by this comparison.
