# Replica sweep restore (2026-12-18)

## Counts

| Sweep folder (`.cache/f/lost/`) | Files | Live path already present | Missing live |
|---|---|---|---|
| `1797502701984-sweep` | 294 | 80 | 214 |
| `1797503390054-sweep` | 111 | 111 | 0 |
| `1797506135314-sweep` | 388 | 388 | 0 |

Mapping: a sweep folder mirrors repo-relative paths 1:1 (no manifest). Only the first sweep still had missing files; the stray `undefined` Mach-O binary in each sweep is unrelated and was ignored.

- Missing: 214 (182 source/fixture files, 32 ticket files).
- Restored with `cp -n`: 91 (59 referenced source/fixture files, 32 ticket reports/scripts).
- Skipped as unreferenced: 123. They are older layouts of modules that live code has since refactored. Example: the `layout/{🗣️dsl,🔣️json,🌐️source}` split was replaced by live `📐️core.rs` and `🧾️metadata.rs`. Other examples are the xml `🧵️writer/*` micro-modules and the `🧪️tests/*` of removed modules.

Reference test: a live file holds a quoted path that resolves, relative to the referring file, to the swept path. This covers `#[path]`, `include_str!`, TS imports, Cargo `path =` and JSON/semio refs. It was applied transitively through the swept copies, so tests and fixtures of a restored module count as referenced.

## Restored source files (59, grouped by folder)


- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🧬️generate/🪟️windows/📝️form/🧪️tests/🔬️unit`
  - `📝️font-family.rs`
  - `🧫️font-family.json`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/🏭️factory`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/📥️source`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/🧪️tests`
  - `🔣️.json`
  - `🦀️.rs`
  - `🧬️.json`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/🧵️program`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛰️owner-and-io/📝️text-preview/🔎️scan/🧪️tests`
  - `🔣️cases.json`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛰️owner-and-io/📝️text-preview/🔎️scan`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛰️owner-and-io/📝️text-preview`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📐️drawing-frame/🧪️tests`
  - `🔣️.json`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📐️drawing-frame`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🧫️fixtures`
  - `🖍️preview-primitives.json`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🖼️edited-svg`
  - `🔣️.json`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/📝️text/📨️invocation`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/📝️text/🔎️candidate`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/📝️text/🧳️custody`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/📝️text`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/📝️text-reply`
  - `🔣️reply.json`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🖼️render-body`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️obj-export/🧵️work`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️stl-export/📥️source`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️stl-export/🧵️work`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/📚️catalogue`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🎬️app-io`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔺️mesh-bridge/🔺️stl-cursor/🧪️tests`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔺️mesh-bridge/🔺️stl-cursor`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔺️mesh-bridge/🗽️obj-cursor/🧪️tests`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔺️mesh-bridge/🗽️obj-cursor`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🔎️direct-export`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🧫️fixtures`
  - `🔎️direct-export.json`

- `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/🧵️retained-source/🧵️export-input/🧪️tests`
  - `🔣️.json`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/🧵️retained-source/🧵️export-input`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/🧵️retained-source/🪟️preview-scope/🧪️tests/🧫️fixtures`
  - `🔣️.json`

- `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/🧵️retained-source/🪟️preview-scope/🧪️tests`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/🧵️retained-source/🪟️preview-scope`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/🧪️tests`
  - `🔣️incremental-export.json`

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/🚪️io/🗃️natural/🧪️tests/🔬️records`
  - `🦀️.rs`

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/🧪️tests/🧫️fixtures/⏱️incremental-records`
  - `🔣️.json`

- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧪️tests/🧹️capture-close`
  - `🔣️.json`

- `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/📤️export`
  - `📐️stl-cases.json`
  - `📐️stl.ts`

- `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🔤️generation2d-mounted-text`
  - `🗣️.dsl.semio`
  - `🦀️.rs`

- `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🖼️generation2d-mounted-svg`
  - `🔣️.json`
  - `🦀️.rs`

- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🎮️controlled/🧪️tests/🧫️fixtures`
  - `denial-scope.json`

- `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧪️tests/🧫️fixtures`
  - `recovery.json`
  - `recovery.schema.json`

- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🔣️rectangle-pack/🧪️tests`
  - `🔣️.json`
  - `🦀️.rs`

- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🔣️rectangle-pack`
  - `🦀️.rs`

- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⏱️eval-session/🧪️tests/🔗️evaluation-lease`
  - `🔣️channels.json`

## Restored ticket files (32)

Reports and scripts under `.🧬semio/🦑️repo/🎫️tickets/🎆️26/`. Ticket rules say to keep them, so they were restored even though no code references them.

- `🌙️12/☀️05/` (1): `inline-xml-writer-laws.cjs`
- `🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END/` (24): the `.md` reports and two `.cjs` scripts
- `🌙️12/☀️10/FLEET-SSH-MESH-AND-SELF-HEALING/` (2): `mesh-launch-regression.py` and `g1-m02-local-recovery-2026-12-16.md`
- `🌙️11/☀️27/PREVENT-OUT-OF-APPLICATION-MEMORY-PAUSES-ON-LOW-RESOURCE-MACHINES/` (5): the `.md` reports

## Cause

The folder name `<ms>-sweep` comes from the mesh gate verb `sweep-lost`, not from the engine's conflict handling. Conflict handling uses `<hlc>` folders such as `…-g1-m04`.

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs`, `meshSweepLostV1` (line ~786): `lostSweepV1(worktree, input.stamp ?? \`${nowMs}-sweep\`, input.rows, policy)`.
- The same folder's `🧺️lost/🟨️.mjs` implements it: it moves the named files, with their paths kept, to `<worktree>/.cache/f/lost/<stamp>/`.
- Intent, from the docstring: "clear a worktree of its local-only files before a rebaseline is lifted", so the mesh never sees them as unknown paths.
- Trigger: a caller (fleet or rebaseline tooling over the mesh gate) sends `{rows}` on stdin. It treats the files as local-only, meaning not in the journal manifest and not yet published. The gate performs no check that the files are still live work.
- Result: the unpublished in-flight files of several agents were moved out of the shared worktree. This sweep has a mix of stale pre-refactor files and live work, and the sweep cannot tell them apart. The 123 skipped files do not need action.
- Possible hardening (replica code unchanged): `sweep-lost` should refuse paths that source files or Cargo/TS reference, or the caller should publish first.
