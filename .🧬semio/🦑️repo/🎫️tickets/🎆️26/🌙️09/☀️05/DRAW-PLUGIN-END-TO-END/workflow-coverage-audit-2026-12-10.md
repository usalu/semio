# Draw workflow coverage audit

This is a static, scoped review on 2026-12-10; no test was run and no claim of a passing current build follows. The existing Draw end-to-end ticket is the workspace. The Running Draw goal is the relevant product goal.

## Surface and evidence

The editor command tree under `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands` contains commands for canvas pointers and drafts, selection edits, nudge, path editing, Boolean combinations, fill and opacity, layer add/delete/duplicate/move/visibility, layer-tree drop, camera and zoom, examples, document replacement, SVG/image import, export and engagement. Command presence alone does not establish a working user workflow. The viewer command route accepts camera actions only (`✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs:144`).

The shared-fixture native tests at `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🧪️tests/🔬️unit/🦀️.rs` exercise conversion, locked/unsupported rejection, duplication IDs, arrangement in nested transforms, stacking and ungrouping. These substantiate command planning and document mutation, not pointer reachability, rendering, persistence or latency.

The authored browser journey is `✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔣️.json`, executed by `✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs`. It covers English and German boot, blank/demo selection, clipboard copy/paste/cut, folder attachment, one rectangle gesture, undo/redo, persistence, PDF export and reload. Its oracle compares independently rendered PDF pixels (`✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔮️cases.json`). Export timings are recorded in the runner around lines 151–168; this journey has no declared interaction-latency percentile or budget.

## Uncovered end-to-end workflows

The following are coverage gaps in that authored browser journey, not proof the features fail: other shape and freehand tools; path control-point and segment editing; multi-selection and marquee; move/resize/rotate and keyboard nudge; layer visibility, locking, nesting, ordering, duplication and group/ungroup; fill, stroke, gradients and opacity; Boolean operations and shape conversion; camera pan/zoom and hit testing under transforms; cancellation and draft escape; SVG/image import and other export formats; viewer behavior; multi-document and multi-user interruption/reconnect; accessibility by keyboard; and large-document editing. Native mutation fixtures cannot establish these UI-to-persisted-result paths.

Prioritize a real pointer/keyboard journey that creates heterogeneous objects, multi-selects, transforms, groups and edits style/path, undoes/redoes and reloads while checking exact document state and rendered result. Add separate locked/hidden/nested-object and cancellation cases, then viewer, accessibility and concurrent/reconnect journeys. Measure warm and cold first interaction, pointer-to-present, selection, pan/zoom and committed edit at small and representative large layer counts with explicit percentile budgets and correctness checks. Keep correctness, throughput and latency evidence separate; a recorded export duration alone is not a performance gate.
