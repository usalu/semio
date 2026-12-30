# Native locked-preview keyboard overflow slice

The WGPU surface accepts Page Up and Page Down for a locked, singly selected widget only when a descendant preview region has keyboard focus, a matching model revision has been presented, and exactly one vertical overflow has a projected, enabled scroll region. This deliberately covers Checklist-style containers; viewer, regionless-only, horizontal and multiple-overflow cases remain unsupported. Offsets change only in retained view state and no document action is emitted. At a boundary the focused preview still owns the key. Locked region focus navigation remains available, but activation and Alt-arrow reorder are rejected for a locked widget.

## Presented owner and repaint

Paint previously wrote its host-keyed region/overflow cache before the frame was accepted. Same-document candidate geometry could therefore be mistaken for visible geometry even when the revision matched. Paint now stages an independently copied selected-target snapshot at complete; the existing chrome-ledger seal, acknowledge and discard calls pass their exact presentation witness through the already-dependent ui-engine-focus crate. The key handler reads only the acknowledged snapshot and verifies its revision, block and focused region. A changed accepted focus identity clears both the snapshot and the region focus. The established surface-key route first checks accepted window generation, retained scene node, host, pending close and host retirement. These are source-level integration changes, not mounted proof.

Native input enqueue calls scheduler.invalidate(INPUT_STATE). The focus change intentionally invalidates the previously accepted target; the existing Enter navigation can still focus a region from painted region data, and a consumed Ink key now explicitly calls the retained UI engine's request_paint for the focused window. This addresses the separate risk that input invalidation schedules a frame without dirtying the retained window. The next accepted paint can publish the new target, and a consumed page key requests another paint for the changed offset. Actual keyboard, accessibility and paint scheduling have not been executed.

## Verification

The painted native regression covers focused entry, denied locked activation, paging and boundary, no document action, focus invalidation, viewer rejection and stale document. An additional lower-level native regression stages, seals, discards and acknowledges competing targets and checks which receives the scroll. Both are authored, uncompiled and unrun; they do not prove the real window/retirement route. The neutral fixture 🧫️native-readonly-overflow.json and lodash oracle 🧪️native-readonly-overflow-oracle.mjs passed in repo run 20261228T063910292Z-55376-wj8i5i; the oracle checks fixture arithmetic only, not Rust production execution.

Tree-sitter with an invalid-control check accepted the five currently changed Rust files with no syntax diagnostics in run 20261228T064358821Z-80738-wnxllo. This is grammar evidence only, not a Rust typecheck. The earlier rustfmt check 20261228T063922924Z-56481-whkyu4 was cancelled while waiting for capacity before execution. No Cargo or browser was started. Type checking, actual keyboard routing, accepted-frame lifecycle, visual results, focus transition, retirement, and screen-reader announcements require admitted native tests.

Product files under 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements: 🎞️Scenes/🎯️targets/🧊️wgpu/🖋️ink-canvas-render/🦀️.rs; 🎞️Scenes/🎯️targets/🧊️wgpu/✒️ink-canvas-model-state/⌨️ink-surface-keys/🦀️.rs; 🗣️Interpreter/🎯️targets/🧊️wgpu/🖋️ink-and-vfs-focus/🦀️.rs; and 🗣️Interpreter/🎯️targets/🧊️wgpu/🎯️chrome-ledger/🦀️.rs. Native tests are in 🎞️Scenes/🧪️tests/🔬️wgpu-ink-surface/🦀️.rs.


## Native thread and type review

The native host source explicitly runs paint and packet construction in a worker closure and frame presentation on the original UI caller. The former INK_VIEWS thread-local map made the staged overflow visible only on the painting thread, so the chrome-ledger seal/acknowledge or discard on the caller could see a different map. FOCUSED_INK_SURFACE was also thread-local despite worker scene input installing it and caller-side acknowledgement preparing and committing its rebase. These are source-demonstrated cross-thread custody defects; the individual frame schedule has not been observed in a native run.

Both native owners now use the repository's existing WorkerCell, whose production build is a shared OnceLock<Mutex<_>>; wasm retains the prior thread-local representation. WorkerCell uses per-test-thread isolation under its testkit configuration. The existing call sites continue through the shared with/borrow interface. Inspection found no INK_VIEWS closure that recursively acquires that same owner; focus identity changes acquire the focus owner before the view owner, and the reviewed chrome-ledger path takes UI engine then focus. This is a bounded source audit, not a proof of all renderer lock orders. Other pre-existing editor and clipboard stream thread-locals were not changed and their cross-thread behavior remains unresolved.

Two native integration tests were added in conventional Cargo tests directories without changing any manifest: ✒️scene-ink/📦️packages/🦀️rust/tests/ink_view_threads.rs and 👆️ui-engine-focus/📦️packages/🦀️rust/tests/ink_focus_threads.rs, relative to 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu. Each is compiled as a production-linked library dependency, creates ownership on one OS thread, reads it on another and checks explicit revocation. They skip wasm and a directly enabled testkit; do not activate testkit transitively when proving the production handoff. Neither test mounts the real UI, verifies actual window retirement, or tests the complete paint/ack/key pipeline.

The maintained tree-sitter probe accepted the two changed Rust source files and both integration test files in 20261228T072211899Z-47266-ibc8za; this is syntax only. Dry route 20261228T071927508Z-29714-witff2 identified package semio-renderer-wgpu-scene-ink and its --lib test route for the two existing painted and accepted/discard tests. The dry route also reported starting background snapshot promotion process 29975 automatically; no Cargo or native test was launched by this audit. Normal admission must run:

1. The repository test-file route for 🎞️Scenes/🧪️tests/🔬️wgpu-ink-surface/🦀️.rs, specifically locked_selected_widget_scrolls_without_publishing_edits_and_rejects_stale_paint and locked_overflow_uses_only_acknowledged_paint_and_discards_candidates.
2. The package semio-renderer-wgpu-scene-ink integration target --test ink_view_threads with no testkit feature.
3. The package semio-renderer-wgpu-ui-engine-focus integration target --test ink_focus_threads with no testkit feature.
4. The previously documented accepted Ink focus and forward/reverse shell-ring tests in 📓️wgpu-ink-keyboard-boundary.md, plus a mounted cross-thread paint/accept/key/retirement test and accessibility review.

The two new integration tests are conventional Cargo-discovered targets; their admission through the repo test router and their actual compilation have not yet been verified. A syntax pass cannot certify dependency feature resolution, Send bounds, mutex behavior or deadlock freedom.


The dry route's declared file-level command and the planned explicit cross-thread integration targets are below. They are reviewable commands, not executed results; the Cargo router still has to admit and resolve the two auto-discovered integration targets.

```sh
SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off repo test-file --remote-only -- '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-ink-surface/🦀️.rs'
SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off SEMIO_UNIT_CACHE_REMOTE=on repo capacity run --memory=768 -- repo cargo --store=shared --configuration=prototype --parallelism=1 --offload=distribute -- test --locked --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/✒️scene-ink/📦️packages/🦀️rust/Cargo.toml' -p semio-renderer-wgpu-scene-ink --test ink_view_threads -- accepted_ink_view_survives_thread_handoffs_and_revokes --exact
SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off SEMIO_UNIT_CACHE_REMOTE=on repo capacity run --memory=768 -- repo cargo --store=shared --configuration=prototype --parallelism=1 --offload=distribute -- test --locked --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/👆️ui-engine-focus/📦️packages/🦀️rust/Cargo.toml' -p semio-renderer-wgpu-ui-engine-focus --test ink_focus_threads -- accepted_ink_focus_survives_thread_handoffs_and_revocation --exact
```

The final cfg-scoped integration sources were parsed again without grammar diagnostics in 20261228T072332816Z-55658-4ip1ga.
