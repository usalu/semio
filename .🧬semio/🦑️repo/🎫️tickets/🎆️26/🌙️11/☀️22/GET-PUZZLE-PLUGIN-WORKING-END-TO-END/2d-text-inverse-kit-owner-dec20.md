# Puzzle 2D text-inverse and editor kit source ownership

The live text-inverse crate compiles the authored editor kit directly in addition to the registered crate that owns it. Its host test includes the kit's test modules and fixtures under both package identities. The local mirrors that use the text-inverse kit path can keep that import when text-inverse reexports the existing kit crate. The authored kit source and tests can then compile in their intended package.

Repository source census for the text-inverse host closure:

| Mount | Files | Bytes | Active lines |
| --- | ---: | ---: | ---: |
| Current | 37 | 377,122 | 4,657 |
| Existing kit owner reexport | 22 | 220,746 | 3,013 |
| Configured maximum | 32 | 262,144 | 4,000 |

The staged manifest propagates the existing kit `testkit` feature, and the staged artifact script adds the kit to the normal test package list. The pinned offline Cargo plan resolved a 1,452-unit graph for the real kit and text-inverse packages. The kit reaches 1,226 units and has no path to a text-inverse unit. Every registry and Git package in the plan matches the seeded hub lock. The reexport still requires compilation. The staging files are under `🗑️generated/2d-text-inverse-kit-stage`. The source census is in `🗑️generated/2d-text-inverse-source-roster-dec20.json`.

The live text-inverse crate has not been switched while the browser compiler is using the dependency graph captured at its start.

Pinned Cargo planning also resolved the two original package roots for both Wasm targets after the missing dependency files were recovered. The WASIp2 graph contains 1,196 units and the browser graph contains 1,369 units. Neither kit dependency closure reaches a text-inverse unit. The live reexport and its registered test-list change still need compilation.
