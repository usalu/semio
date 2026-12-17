# Machine Capability Address Contract

The existing AddStep exact-pair path resolves the capability on the requested installed machine using find_capability. A partial address previously entered the generic measure path, potentially creating an unrelated operation. AddStep now emits nothing for either partial address, as it already does for an unknown exact pair. Measure-only invocations are now rejected at action decoding; the typed command requires both identifiers.

Files changed:
- ✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🪜️step/🦀️.rs
- ✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs
- ✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/machine-address.json
- ✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️machine-address.schema.json
- ✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/machine-address.test.ts

Verification: AJV fixture schema test passed (1 test). The Rust executable test covers both partial addresses and unknown machine and capability pairs, but repo test-file failed before running it: the repository runner imports missing export readRemoteCacheRefusalReasonsV1 from remote-cache/fleet/client-counters. No Rust execution or red test result was obtained. The AJV test validates fixture shape only, not behavioral equivalence.

Managed focused Cargo retry: the broker allocated a fresh lane, compiled editor and OS dependencies for several minutes at one job, and was interrupted (exit 130) before the test ran to avoid a component build. The missing runner export would require collecting refusal reasons; current counters only record aggregate refusals.

## Exact Commands and Catalogs

AddStep now requires machineId and capabilityId; the typed command no longer accepts measure-only requests. Exact lookup and capability rules remain required. Unaddressed face drags emit nothing rather than fabricating a provenance; a rejected pointer placement keeps its armed utility. Arming consults the chosen capability without testing an arbitrary world coordinate.

The workshop default is empty, the built-in wildcard catalog and automatic capability lookup are removed, and the two demo documents retain their named machines with wood/concrete catalog ids. Existing demo step measures and their named origins are unchanged.

Additional changed paths (all under ✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d unless stated):
- 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️editor-impl/🦀️.rs
- 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🌍️world/🦀️.rs and its 🧪️tests/🔬️unit/🦀️.rs
- 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs
- 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs, 📸️snapshot/🦀️.rs, 📸️snapshot/🪚️machines-and-catalogs/🦀️.rs, 💡️inferences/🦀️.rs, 🔺️diff/🧪️tests/🔬️unit/🦀️.rs, and 🧪️tests/🔬️unit/🦀️.rs
- 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs
- 🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🎬️demo/🗣️.dsl.semio and 🌲️concrete-forest/🗣️.dsl.semio
- 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⏱️undo-latency/🦀️.rs, 🎮️interaction-behavior/🦀️.rs and utility-ownership.json, 🔬️unit/🧩️contributions-and-examples/🦀️.rs, 🔬️unit/🧵️command-surface/🦀️.rs, 🔬️unit/🪧️pane-smoke/🦀️.rs, 🕰️history-archive-door/🦀️.rs, 🚪️archive-door/🦀️.rs
- 🧪️tests/🔬️unit/🦀️.rs

The independent Bun test passes two cases (AJV validates the address fixture and a structural inventory checks each demo origin names a machine with its real catalog id). It does not parse the DSL or execute Rust. A repo semio verify attempt invoked generated-source Cargo preparation and was stopped, exit 130, before verification. Rust behavioral tests remain unexecuted.
