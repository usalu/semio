# Acoustic native compilation boundaries

The repository size report for the Hub component showed 414,756 source bytes against 262,144 and 6,191 active lines against 4,000. It counted 27 of 32 source files. A separate inventory put the editor with its reachable UI and job modules at about 264 KB, so moving that entire group into one new crate cannot meet the size target.

The dependency direction supports a thin Hub assembly above s-plugin room, editor, and specular-analysis libraries. The room layer can own the snapshot, mutations, wire schemas, carrier conversions and analytical commands. The editor layer can own the forms, preview and retained-window orchestration. The specular job, config and projection need an explicit API at their current mutual references. The WAV exchange module now owns the impulse cursor shared with playback. The room example tests use the authored source directly, while the Hub assembly test checks editor registration. Those modules no longer depend on playback or editor internals respectively. The component and simulation currently belong to separate Hub and Acoustic Cargo workspaces, with separate locks. Any split must update the workspace registrations and locks and verify the assembled component still declares the same artifact dialect and surfaces.

The repository documents source admission for each Cargo unit. The audit did not establish that the specific size checks block publishing, so these numbers remain an architectural finding. The current component and ProgramBridge checks still wait in the host memory queue. A live build is required before judging whether packaging and acceptance succeed.

## Implemented split

The Acoustic workspace now owns separate room, specular analysis, and editor libraries alongside the simulation engine. The Hub component retains the `semio:acoustic` assembly, its adapters and acceptance tests. The editor owns UI and per-window configuration. It delegates retained numerical work to the specular library. Room codecs, schema files, example scenes and exchange routes are in the room library. Both WAV delivery paths still use the same cursor.

- Cargo updated both lockfiles offline. A subsequent locked offline resolution and workspace metadata check verified all four libraries and their dependency direction. Receipt 20261231T174729633Z-17470-9tse7l.
- The repository limits check reported zero violations across the Hub, room, specular and editor compilation units. The editor remains close to its boundary at 258,842 of 262,144 source bytes and 3,412 of 4,000 active lines.
- All 30 moved or assembled Rust sources parsed with the declared Rust edition. Embedded files resolve. Receipt 20261231T174748141Z-19400-0noq4q.
- All 88 app and schema tests passed after moving the native schema sources. Receipt 20261231T174748156Z-19402-chuetl. The staged Pages release still matches its 18-asset integrity declaration. Receipt 20261231T174517353Z-4285-ep8gsw.

Managed native compilation and live Hub acceptance remain pending. The Catalog still exposes no Acoustic capabilities.

## Trusted Hub activation

The generated s catalog discovers `semio-hub-acoustic-component` in its source registry. Its deployed catalog omits Acoustic and records an `invalid-descriptor` diagnostic because the owner has no canonical `🔣️.json` and `🛂️.descriptor.semio` pair. All three trusted-bootstrap preflights stop at the missing catalog entry. Catalog generation consumes these files and cannot create them.

The component-owned producer is `repo run workspace:components -- describe acoustic --profile prototype`. The current run captured its source snapshot and reached `door.capacity`, where it is waiting for 640 MB. The existing Hub component and desktop compiler checks are also waiting for local memory. A separate bounded fleet check of the four-member Acoustic workspace obtained a fresh requester replica position, prepared and uploaded the action, and entered the scheduler queue. The scheduler finished with a 900-second timeout. The responding workers were drained and none took the operation.

The Hub acceptance probe now verifies the canonical descriptor pair and its declared STL import and export, CSV analysis export, and WAV response export before starting the local Hub. The TypeScript probe transpiles successfully, and the canonical decoder was verified to return the same exchange-route shape from Layout’s committed descriptor. Running the Acoustic preflight in the current checkout confirmed that it reaches the Acoustic owner and stops on the missing descriptor. Successful publication still requires the emitter output, a rebuilt catalog, and the complete two-author Hub probe.

The host acceptance probe covers the native scene media port. STL, CSV and WAV use the registered dialect conversion routes over native snapshot packs. The existing Puzzle integration test can send a real guest I/O job, and its actor lifecycle and capacity assertions are Puzzle-specific. The covered boundary and prerequisites for a reusable Acoustic host test are documented in [host-conversion-boundary.md](host-conversion-boundary.md).

The cross-crate review confirmed path resolution, public exports, and direct-dependency declarations by inspection. Its separate report is `rust-boundary-review.md`. Compiler verification is pending.

## Artifact exchange verification

The hub component now has a registered-route STL round-trip test using the real assembled plugin and Semio's original-owner I/O harness. The room crate also has an ASCII and binary STL import test based on the shared language-neutral geometry fixture. The raw decoder is bounded to 64 KiB and reuses the same envelope validation as the native STL artifact route. The editor picker still needs a controlled paged reader before the raw decoder is reachable from a native import action. [Registered route probe](REGISTERED-IO-PROBE.md) · [Native STL import](NATIVE-STL-IMPORT-SEAM.md)

The native editor declares a retained CSV media output at `analysis:out`. The two-author Hub probe now exports CSV from the saved room and checks rows for both listeners, octave bands, reverberation time, and the edited source-to-listener distance. Rust parsing and source limits passed. The managed compiler and trusted Hub probe have not executed. [Native CSV output](native-analysis-export.md)

The standalone Acoustic lockfile refreshed and resolved all four workspace members. The Hub lockfile refresh found a separate incomplete Raster PSD ingress crate declaration. Acoustic’s Hub lock entry was reconciled from Cargo metadata using only package identities already present in the lock. Full Hub resolution still requires the missing Raster manifest. Fleet blocker `g1-m21-805` tracks that upstream condition. A targeted managed check of the Acoustic room crate is queued independently of Hub resolution.
