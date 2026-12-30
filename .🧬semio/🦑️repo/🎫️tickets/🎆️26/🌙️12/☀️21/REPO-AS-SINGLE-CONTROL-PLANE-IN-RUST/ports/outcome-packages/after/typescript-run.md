# TypeScript tests before and after the packages (2026-12-23)

Run in my copy of the tree, one file at a time, inside a sandbox without network, `rustc`, the fleet store or writes to the live tree.
555 of about 4,790 test files: the ones next to changed TypeScript, every one that expects a sentence the packages removed, and the ones that read the setup script.
The other files were not run. A search over all of them for removed sentences found no further one, but it only sees sentences written out in full.

Columns are passed / failed: before the packages, after them, and now with `typescript-leftovers.patch`.
115 files were red after the packages.

## Changed or run again with the patch

| file (below `🔨️modules/`, or from the root) | before | after | now | still red because |
| --- | --- | --- | --- | --- |
| `📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🧪️tests/🧱️record-homes/🟦️.test.ts` | 0 / 3 | 0 / 3 | 1 / 2 | expect(received).toHaveLength(expected) |
| `📚️library/🏗️build/⚙️operations/🧪️tests/native-service.test.ts` | 1 / 0 | 0 / 1 | 1 / 0 |  |
| `📚️library/🏗️build/⚙️operations/🧪️tests/📖️help-runtime/🟦️.ts` | 2 / 0 | 0 / 2 | 2 / 0 |  |
| `📚️library/🏗️build/⚙️operations/🧪️tests/🟦️.ts` | 22 / 1 | 22 / 1 | 22 / 1 |  |
| `📚️library/🏗️build/⚙️operations/🧪️tests/🧭️help-offline/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | tools en: [script] {"owner":"repository:build","command":"repo","stage":"loading"} |
| `📚️library/🏗️build/🌐️remote-execution/⌨️command/🧪️tests/🟦️.ts` | 8 / 1 | 8 / 1 | 9 / 0 |  |
| `📚️library/🏗️build/🔌️backends/🧪️tests/🟦️.ts` | 14 / 0 | 13 / 1 | 14 / 0 |  |
| `📚️library/🏗️build/🔧️tools/🐙️semio/🧪️tests/🟦️.ts` | 66 / 0 | 64 / 2 | 66 / 0 |  |
| `📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🧪️tests/🔱️warm-jobs/🟦️.ts` | 5 / 0 | 4 / 1 | 5 / 0 |  |
| `📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🧪️tests/🪆️captured/🟦️.ts` | 8 / 0 | no answer in time | 8 / 0 |  |
| `📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🧪️tests/🪢️late-refusal/🟦️.ts` | 3 / 0 | 2 / 1 | 3 / 0 |  |
| `📚️library/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🧪️tests/🔁️observation/🟦️.ts` | 4 / 0 | 3 / 1 | 4 / 0 |  |
| `📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🚶️repository-walks/🟦️.ts` | 4 / 4 | 3 / 5 | 4 / 4 | step 0: crates asked again |
| `📚️library/🏗️build/🚪️door/🧪️tests/🟦️.ts` | 16 / 0 | 15 / 1 | 16 / 0 |  |
| `📚️library/🏗️build/🦀️rust-change/⌨️command/🔭️dependents/🧪️tests/🟦️.ts` | 1 / 0 | 0 / 1 | 1 / 0 |  |
| `📚️library/🏗️build/🧪️tests/🕸️graph/🎯️source-demand/🟦️.ts` | 32 / 2 | 30 / 4 | 32 / 2 | Cannot find module '🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts' |
| `📚️library/🏗️build/🧭️invocation/🧪️tests/🛰️plan/🟦️.ts` | 15 / 7 | 14 / 8 | 15 / 7 | ENOENT: no such file or directory, open '.cache/f/host-log/host-32bdc3797450.log' |
| `📚️library/🏗️build/🧹️cache-gc/🚪️removal-door/🧪️tests/🟦️.test.ts` | 9 / 1 | 10 / 2 | 10 / 2 | expect(received).toEqual(expected) |
| `📚️library/🏗️build/🪶️bounded/🌊️node-stream/🧪️tests/🌊️batches/🟦️.ts` | 5 / 0 | 4 / 1 | 5 / 0 |  |
| `🔩️native/🥾️bootstrap/🧪️tests/🧰️toolchain/🟦️.ts` | no answer in time | 34 / 19 | 55 / 0 |  |
| `🚀️launcher/📥️install/🧪️tests/🟦️.ts` | 9 / 3 | 8 / 3 | 8 / 3 | needs `rustc`, closed here |

## Red and untouched

These fail in the same way without the packages, unless "before" says otherwise.

| file (below `🔨️modules/`, or from the root) | before | after | now | still red because |
| --- | --- | --- | --- | --- |
| `🏃️process/🏗️build/🏠️machine-state/🧪️tests/🎚️placement.test.ts` | 2 / 1 | 2 / 1 | 2 / 1 | expect(received).toBe(expected) |
| `🏃️process/🏗️build/🏠️machine-state/🧪️tests/🔒️spelling/🟦️.ts` | 1 / 1 | 1 / 1 | 1 / 1 | expect(received).toEqual(expected) |
| `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧪️tests/funded-child-custody.test.ts` | 6 / 1 | 6 / 1 | 6 / 1 | expect(received).toThrow() |
| `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧪️tests/mounted-request.test.ts` | 0 / 1 | 0 / 1 | 0 / 1 | Mounted request comparator required |
| `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧪️tests/persistent-quota.test.ts` | 3 / 1 | 3 / 1 | 3 / 1 | expect(received).toContain(expected) |
| `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧪️tests/🚚️journal-relocation/🟦️.ts` | 1 / 1 | 1 / 1 | 1 / 1 | Closed journal projection fields required |
| `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧪️tests/🪦️settlement/🟦️.test.ts` | 2 / 1 | 2 / 1 | 2 / 1 | expect(received).rejects.toThrow(expected) |
| `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧪️tests/🪶️append-boundary/🟦️.test.ts` | 0 / 1 | 0 / 1 | 0 / 1 | expect(received).toBe(expected) |
| `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🧪️tests/📥️receipt/🟦️.ts` | 1 / 1 | 1 / 1 | 1 / 1 | Original parent Script process invocation required |
| `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/🔗️bundle/🟦️.test.ts` | 1 / 1 | 1 / 1 | 1 / 1 |  |
| `💻️client/🔌️mcp/📥️installation/🧪️tests/🟦️.ts` | 9 / 2 | 9 / 2 | 9 / 2 | publishGrantReaderManifestV1 is not defined |
| `📚️library/⚖️laws/🧩️plugin-consistency/🔌️plugin-architecture/🧪️tests/🔌️architecture/🟦️.ts` | 2 / 10 | 2 / 10 | 2 / 10 | Invalid taxonomy schema: |
| `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/📥️parent/🟦️.ts` | 19 / 26 | 19 / 26 | 19 / 26 | Original parent Script process invocation required |
| `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | private-repository-parent-too-deep:.cache/test-sandbox,/private/tmp/claude-501/s/593184608116/s |
| `📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🎛️operation/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | private-repository-parent-too-deep:.cache/test-sandbox,/private/tmp/claude-501/s/593184608116/s |
| `📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | private-repository-parent-too-deep:.cache/test-sandbox,/private/tmp/claude-501/s/593184608116/s |
| `📚️library/⚡️caching/📦️artifacts/🔒️bounded/🧪️tests/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | private-repository-parent-too-deep:.cache/test-sandbox,/private/tmp/claude-501/s/593184608116/s |
| `📚️library/⚡️caching/🕸️graph/🏁️startup/🚏️admission/🧪️tests/🟦️.ts` | 54 / 1 | 54 / 1 | 54 / 1 | expect(received).toBeGreaterThan(expected) |
| `📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🌐️system/🧪️tests/🟦️.ts` | 20 / 7 | 20 / 7 | 20 / 7 | expect(received).toContain(expected) |
| `📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler/💾️state/🧪️tests/🎟️funding/🟦️.ts` | 6 / 8 | 6 / 8 | 6 / 8 | Original parent Script process invocation required |
| `📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler/💾️state/🧪️tests/🟦️.ts` | 20 / 3 | 20 / 3 | 20 / 3 | Original parent Script process invocation required |
| `📚️library/⚡️caching/🦀️cargo/📦️units/🧪️tests/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | Closed authorizer relative source path required: "../../../../../../..🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️types |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🆘️host-free/🧪️tests/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | Export named 'laneImageHostKeepBytesV1' not found in module '🧰️framework/🛍️products/🦑️repo/🔨️mo |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🧪️tests/🟦️.ts` | 24 / 2 | 24 / 2 | 24 / 2 | expect(received).toEqual(expected) |
| `📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🧪️tests/enum-numbers/enum-numbers.test.ts` | 0 / 2 | 0 / 2 | 0 / 2 | expect(received).toBe(expected) |
| `📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🧪️tests/🔗️en1998-shell.test.ts` | 1 / 6 | 1 / 6 | 1 / 6 | ENOENT: no such file or directory, open '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️sch |
| `📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🧪️tests/🔗️graphql-refs/🟦️.test.ts` | 1 / 3 | 1 / 3 | 1 / 3 | expect(received).toEqual(expected) |
| `📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🧪️tests/🛰️aggregate-numbers/🟦️.test.ts` | 0 / 6 | 0 / 6 | 0 / 6 | expect(received).toEqual(expected) |
| `📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🧪️tests/🛰️en1998-shell.test.ts` | 0 / 1 | 0 / 1 | 0 / 1 |  |
| `📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🧪️tests/🛰️field-numbers/🟦️.test.ts` | 0 / 9 | 0 / 9 | 0 / 9 | expect(received).toEqual(expected) |
| `📚️library/🏃️process/🦀️cargo/🎯️exact/🧪️tests/🎟️phase/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | Original parent Script process invocation required |
| `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts` | 25 / 3 | 26 / 2 | 26 / 2 | Executable not found in $PATH: "node" |
| `📚️library/🏗️build/🏃️execution/🧪️tests/🟦️.ts` | 2 / 1 | 2 / 1 | 2 / 1 |  |
| `📚️library/🏗️build/🏛️sealed/🧪️tests/🛟️last-proven/🟦️.ts` | 11 / 1 | 11 / 1 | 11 / 1 | [implementation] No sealed snapshot exists yet and the live tree cannot be promoted: (strict-parse):0:0 [implementation] |
| `📚️library/🏗️build/🏡️resident/🧪️tests/📐️booking/🟦️.ts` | 8 / 1 | 8 / 1 | 8 / 1 | a task selection reads under the kind tasks |
| `📚️library/🏗️build/📤️arguments/🧪️tests/🧳️two-checkouts/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | Original bounded Nx namespace required |
| `📚️library/🏗️build/📥️caller/🧪️tests/📥️birth/🟦️.ts` | no answer in time | no answer in time | no answer in time | time limit |
| `📚️library/🏗️build/📥️inputs/🌳️owner-view/🧪️tests/🧬️inference/🟦️.ts` | 1 / 1 | 1 / 1 | 1 / 1 | projectSourcePathV1 is not defined |
| `📚️library/🏗️build/📥️inputs/🎯️precision/🧪️tests/🦀️exporters/🟦️.ts` | 2 / 1 | 2 / 1 | 2 / 1 | expect(received).toContain(expected) |
| `📚️library/🏗️build/📥️inputs/🧪️tests/📏️windows/🟦️.ts` | 2 / 2 | 2 / 2 | 2 / 2 | Original parent Script process invocation required |
| `📚️library/🏗️build/📥️inputs/🧪️tests/📤️publication/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | undefined is not an object (evaluating 'limitsSchema.definitions') |
| `📚️library/🏗️build/📥️inputs/🧪️tests/🔑️test-data-reads/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | declared resources equal the harvested data reads |
| `📚️library/🏗️build/📥️inputs/🧪️tests/🟦️.ts` | 3 / 1 | 3 / 1 | 3 / 1 | cold-workspace |
| `📚️library/🏗️build/🔧️tools/🏗️bazel/🧪️tests/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | private-repository-parent-too-deep:.cache/test-sandbox,/private/tmp/claude-501/s/593184608116/s |
| `📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts` | 51 / 5 | 51 / 5 | 51 / 5 | expect(received).toBe(expected) |
| `📚️library/🏗️build/🔬️test-file/🧪️tests/🧫️fixtures/📨️envelope/🟦️.ts` | 0 / 2 | 0 / 2 | 0 / 2 | Original parent Script process invocation required |
| `📚️library/🏗️build/🔬️test-file/🧪️tests/🧫️fixtures/🔴️failing/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | expect(received).toBe(expected) |
| `📚️library/🏗️build/🔬️test-file/🧪️tests/🧫️fixtures/😴️sleeping/🟦️.ts` | no answer in time | no answer in time | no answer in time | time limit |
| `📚️library/🏗️build/🔬️test-file/🧪️tests/🧫️fixtures/🚀️launches/🟦️.ts` | 0 / 3 | 0 / 3 | 0 / 3 | Original parent Script process invocation required |
| `📚️library/🏗️build/🔬️test-file/🧪️tests/🧫️fixtures/🛂️grant/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | expect(received).toBe(expected) |
| `📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🧪️tests/🚧️no-inline/🟦️.ts` | 7 / 1 | 7 / 1 | 7 / 1 | undefined is not an object (evaluating 'silent.observe') |
| `📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🛑️too-heavy/🟦️.ts` | 6 / 1 | 6 / 1 | 6 / 1 | expect(received).toBe(expected) |
| `📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🛟️stopped-wave/🟦️.ts` | no answer in time | no answer in time | no answer in time | time limit |
| `📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🛟️stopped-wave/🧒️child/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | JSON Parse error: Unexpected identifier "undefined" |
| `📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🪂️set-aside/🟦️.ts` | 2 / 1 | 2 / 1 | 2 / 1 | expect(received).toEqual(expected) |
| `📚️library/🏗️build/🕸️graph/📥️inference/🦀️native-manifests/🧪️tests/📋️build-script/🟦️-orig06.ts` | 2 / 0 | 1 / 1 | 1 / 1 | graphReasonOfV1 is not defined |
| `📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🦀️mounted-sources/🟦️.ts` | 4 / 25 | 4 / 25 | 4 / 25 | rustc wrote no dep-info for owner/📦️packages/🦀️rust/🦀️.rs |
| `📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🧩️component-cache/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | plugin |
| `📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🔌️provider-closures/🧪️tests/🟦️.ts` | 5 / 1 | 5 / 1 | 5 / 1 | Tests left 6 process(es) running; they were ended. / Tests haben 6 Prozess(e) laufen lassen; sie wurden beendet. |
| `📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/producer-path.test.ts` | 1 / 1 | 1 / 1 | 1 / 1 | ENOENT: no such file or directory, open '✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/📦️packag |
| `📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/stylesheet-export.test.ts` | 0 / 1 | 0 / 1 | 0 / 1 | expect(received).toBe(expected) |
| `📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/🗂️shared-groups/🟦️.ts` | 0 / 2 | 0 / 2 | 0 / 2 | Cannot find module '🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts' |
| `📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/🪁️program-reads/🟦️.ts` | 3 / 1 | 3 / 1 | 3 / 1 | symlink-file |
| `📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/🫧️take-release/🟦️.ts` | 2 / 1 | 2 / 1 | 2 / 1 | expect(received).toContain(expected) |
| `📚️library/🏗️build/🕸️graph/📥️load/🛟️owner-isolation/🧪️tests/🟦️.ts` | 25 / 1 | 25 / 1 | 25 / 1 | rows that keep changing through every round name the unsettled failure |
| `📚️library/🏗️build/🕸️graph/🕰️generations/🔌️load/🧪️tests/🔒️current-never-builds/🟦️-orig06.ts` | 12 / 1 | 12 / 1 | 12 / 1 | Unexpected current query import ../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/🚦️readiness/🏠️loc |
| `📚️library/🏗️build/🕸️graph/🕰️generations/🔌️load/🧪️tests/🟦️.ts` | 116 / 2 | 116 / 2 | 116 / 2 | expect(received).toBe(expected) |
| `📚️library/🏗️build/🕸️graph/🕰️generations/🧪️tests/🌊️stream/🔌️external/🟦️.ts` | 3 / 3 | 3 / 3 | 3 / 3 |  |
| `📚️library/🏗️build/🕸️graph/🕰️generations/🧪️tests/🌊️wave-retention/🟦️.ts` | 2 / 1 | 2 / 1 | 2 / 1 | expect(received).toThrow(expected) |
| `📚️library/🏗️build/🕸️graph/🕰️generations/🧪️tests/🟦️.ts` | 36 / 1 | 36 / 1 | 36 / 1 |  |
| `📚️library/🏗️build/🕸️graph/🕰️generations/🧪️tests/🤝️handover/🟦️.ts` | 1 / 1 | 1 / 1 | 1 / 1 | expect(received).toBe(expected) |
| `📚️library/🏗️build/🕸️graph/🕰️generations/🧪️tests/🧱️stable-directories/🟦️.ts` | 4 / 1 | 4 / 1 | 4 / 1 | expect(received).toContain(expected) |
| `📚️library/🏗️build/🗓️scheduler/🧪️tests/🛫️single-flight/fingerprint-admission.test.ts` | 2 / 4 | 2 / 4 | 2 / 4 | expect(received).toEqual(expected) |
| `📚️library/🏗️build/🗓️scheduler/🧪️tests/🛫️single-flight/fingerprint-guard.test.ts` | 0 / 1 | 0 / 1 | 0 / 1 | granted |
| `📚️library/🏗️build/🗓️scheduler/🧪️tests/🛫️single-flight/task-log-bounded.test.ts` | 0 / 2 | 0 / 2 | 0 / 2 | ascii-over |
| `📚️library/🏗️build/🗓️scheduler/🧪️tests/🛫️single-flight/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | private-repository-parent-too-deep:.cache/test-sandbox,/private/tmp/claude-501/s/593184608116/s |
| `📚️library/🏗️build/🗓️scheduler/🧪️tests/🟦️.ts` | 42 / 2 | 43 / 2 | 43 / 2 | expect(received).toBe(expected) |
| `📚️library/🏗️build/🛠️cmake/🧪️tests/🍎️system-compiler/🟦️.ts` | 7 / 1 | 7 / 1 | 7 / 1 | expect(received).toContain(expected) |
| `📚️library/🏗️build/🛠️cmake/🧪️tests/🟦️.ts` | 5 / 2 | 5 / 2 | 5 / 2 | Original parent Script process invocation required |
| `📚️library/🏗️build/🧪️tests/🕸️graph/🌱️native-scope/🟦️.ts` | 4 / 1 | 4 / 1 | 4 / 1 | expect(received).toBe(expected) |
| `📚️library/🏗️build/🧪️tests/🕸️graph/🎯️source-demand/🟦️-orig06.ts` | 21 / 13 | 21 / 13 | 21 / 13 | Spread syntax requires ...iterable not be null or undefined |
| `📚️library/🏗️build/🧪️tests/🕸️graph/🛂️admission/🟦️.ts` | no answer in time | no answer in time | no answer in time | time limit |
| `📚️library/🏗️build/🧭️invocation/🧪️tests/🌐️single-service/🟦️.ts` | 0 / 1 | 0 / 1 | 0 / 1 | Checking the Cargo manifests before the project graph is read. \| Die Cargo-Manifeste werden geprüft, bevor der Projektg |
| `📚️library/🏗️build/🧭️invocation/🧪️tests/📌️pinned-reader/🟦️.ts` | no answer in time | no answer in time | no answer in time | time limit |
| `📚️library/🏗️build/🧭️invocation/🧪️tests/🔗️process-chain/🟦️.ts` | 3 / 7 | 3 / 7 | 3 / 7 | Original parent Script process invocation required |
| `📚️library/🏗️build/🧭️invocation/🧪️tests/🟦️.ts` | 6 / 3 | 6 / 3 | 6 / 3 | Executable not found in $PATH: "repo" |
| `📚️library/🏗️build/🩺️preflight/🧪️tests/🧰️toolchain/🟦️.ts` | 2 / 2 | 2 / 2 | 2 / 2 | Dockerfile build-essential |
| `📚️library/🧪️tests/🎛️dashboard-control/🟦️.ts` | 6 / 9 | 6 / 9 | 6 / 9 | run-script |
| `📚️library/🧪️tests/💥️nested-cargo-collision-authority/🟦️.ts` | 24 / 1 | 24 / 1 | 24 / 1 | expect(received).toBe(expected) |
| `📚️library/🧪️tests/🧰️toolchain-pins/🟦️.ts` | 6 / 6 | 6 / 6 | 6 / 6 | expect(received).toEqual(expected) |
| `📚️library/🧪️tests/🧱️root-clean-scaffold-source/🟦️.ts` | 3 / 5 | 4 / 5 | 4 / 5 | Invalid taxonomy schema: |
| `🔩️native/🥾️bootstrap/🧪️tests/🚦️status/🟦️.ts` | 0 / 2 | 0 / 2 | 0 / 2 | expect(received).toEqual(expected) |
| `🧪️test/🧪️tests/🧬️mutation-fixtures/🟦️.ts` | 8 / 3 | 8 / 3 | 8 / 3 | expect(received).toThrow(expected) |
| `🧪️tests/🧱️checked-in-asset-contracts/🟦️.ts` | 5 / 4 | 5 / 4 | 5 / 4 | ENOENT: no such file or directory, open '.codex/config.toml' |
