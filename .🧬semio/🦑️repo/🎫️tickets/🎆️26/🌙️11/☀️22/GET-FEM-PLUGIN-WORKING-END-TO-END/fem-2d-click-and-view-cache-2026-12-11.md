# FEM 2D click and page-ingress view cache (2026-12-11)

Inputs of the brief: `fem-pick-latency-2026-12-11.md` (Rust brief), `fem-page-ingress-copies-2026-12-10.md`. Lane `C:\t\pu` (deleted at the end), scripts kept: `pu-2d-test.sh`, `pu-hub-test.sh`; probe kept: `matrix-v3/view-bytes-probe.mjs`.

## 1. The 2D click

Findings (the brief was half right):
- `Emit::default()` carries `ui_scope: Full`, not "nothing". The no-op return the brief asked for (`Emit::default()`) would have made the release a FULL refresh. Worse, every early return of the pointer handlers (`pointer_down` other buttons, pan and transform utilities, plain pick; `pointer_move` empty batch) used `Emit::default()`, and a plain pick press was `Emit { effects: [interactionSelect], ..Default::default() }`. A `Full` carrier scope absorbs the narrower scope the applied `interactionSelect` declares for itself (`UiDirtyScope::merged_with`: Full absorbs), so every press forced the widest refresh.
- Fix (`✏️editor/🕹️interaction/🖱️canvas-gesture/🦀️.rs`): new `no_refresh()` (scope `None`); `pointer_up` with no tracked gesture returns it (cancelled or not: there is no overlay to clear), a cancelled release of a tracked marquee still returns the window refresh, the plain pick press carries its select effect with scope `None` (the verb declares its own refresh), and the other no-op returns use `no_refresh()`.
- Laws: `a_plain_pick_press_and_its_untracked_release_ask_for_no_refresh_of_their_own` (interaction crate, 13 pass in the filtered run; fails on the old handlers by construction: press and untracked release carried `Full`/`Partial`, not run before the fix), existing `a_cancelled_release_selects_nothing_and_leaves_no_gesture` still holds. Editor suite `command_cost::a_plain_click_costs_two_bounded_commands_and_its_release_does_no_work_of_its_own` (pass), ceilings measured +15 percent:

| command | turns | host turns | items | bytes | ceiling (turns / host / items / bytes) |
| --- | --- | --- | --- | --- | --- |
| press (pick) | 18 | 86 | 815 | 486 232 | 21 / 99 / 937 / 559 200 |
| release (no gesture) | 18 | 86 | 757 | 482 068 | 21 / 99 / 871 / 554 400 |

- Honest residual: a no-op release still pays the floor every typed command pays natively (ingress 294 KB, one result page, its acknowledgement, retirement): 757 items, 48 ms. The framework has no short path for a typed operation that emits nothing (the settle trace shows Worker, Publishing, AwaitingAck, Retiring for it). The brief's "-430 ms" for the release is therefore only partly the handler: in the browser the 430 ms are dominated by the view decode of the page ingress (section 2) and by the Full/Partial republication cascade (now gone: scope `None`). To make the pair cost one command the shell should not send `canvasPointerUp` at all for the select-direct utility (the guest knows nothing is tracked, the shell knows the utility): a TS follow-up, or a framework fast path for empty typed emissions.
- The orphan `🎮️commands/🖱️canvas-pointer-down/🧪️tests/🔬️unit` file (not mounted by any crate) was updated to the new contract.

## 2. Why the page-ingress view cache missed in the browser

Evidence, not guesses:
- The view bytes do NOT differ. `matrix-v3/view-bytes-probe.mjs 2d` records the view context of every command of four warm picks (A, B, A, B): 8 commands (`canvasPointerDown`/`canvasPointerUp`), every one 1 671 bytes, ZERO changed fields between consecutive commands. No counter, timestamp or selection field is in the view. The key is stable.
- The entry differs. The native law drove only the framework verb `interactionSelect`. The browser's pointer commands are typed operations, and the cache never saw them:
  1. `arm_view_cache` keyed only `ActionInvocation`s; a one-shot app command (`CommandInvocation`: inspector edits, add/patch/remove) was never keyed.
  2. For typed operations (also window actions like `canvasPointerDown`, `setCamera`) the cache stash ran after the dispatch and took the view out of the command's metadata, but a typed operation takes the whole metadata (and its view) into its own owner at the dispatch, so the stash found nothing and nothing was ever cached. Only reserved framework verbs, whose metadata stays behind, hit.
- Reproduced natively with the same entry (`poll_kernel_owned`, view with 12 open tree windows): typed `addNode` command, repeat command 15 584 items / 6.45 MB (first 25 397), exactly the browser's 11.7k / 15.3k cascade.

Fix (`🧰️framework/.../🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/`): `metadata.rs` `arm_view_cache(cacheable)` arms every action and command invocation (not artifact commands); `take_view_for_cache` became `share_view_with_cache` (clones the Arc, keeps the digest); `🦀️.rs` shares the view with the instance cache once, immediately before each dispatch (action branch and command branch), for every kind and for typed operations alike, and the old post-finish stash is gone. The probe's usability check (`is_bound_to`) applies to actions only (a command's view is never rewritten). The aliasing (operation holds the same Arc until its retirement; the shared-lease retirement path and `displace_arc` already handle that) is the one the reserved verbs already relied on.

Law (hub fem, `🧪️tests/🔬️page-ingress`): `a_typed_operation_page_shares_the_host_view_independent_of_the_open_tree_windows` (pass; fails before: 15 584 items against the ceiling 1 560). It drives both typed shapes through `poll_kernel_owned` with the page and acknowledgement protocol the shard uses (drive helper now acknowledges result pages; typed operations park until acknowledged): a one-shot `addNode` command and the window action `setCamera` (the same route as `canvasPointerDown`/`Up`), 9 panels, 0 vs 24 open tree windows. Asserts: ceilings, 24 windows cost at most 4 items / 512 B more per window than none, the first command (full decode) costs more than 4x the repeat. The existing `a_select_command_page_...` law and the refused-one-shot law still pass (5 tests in `page_ingress_tests`).

| open tree windows | typed command repeat, items (before / after) | typed action repeat, items (after) |
| --- | --- | --- |
| 0 | 4 967 / 1 232 | 1 763 |
| 12 | 15 584 / 1 232 | 1 762 |

Ceilings (measured +15 percent, 24 windows): command 1 560 items, 2 070 000 B, 34 turns; action 2 030 items, 2 403 000 B, 9 turns.

Not done:
- A native 2D `canvasPointerDown` page-route law. The 2D editor opened through the shard entry with the captured 1 671-byte browser view (fixture drafted, then removed) spins inside the first guest turn after its command page (CPU bound, no gate trace, not diagnosed: no debugger on this box). The typed 3D `setCamera` window action takes the identical operation route and cache path and is the law's stand-in; a 2D variant belongs with the cause of that spin.
- The post-fix wasm has not been measured in the browser (coordinator). Expected: pointer commands from about 11.7k + 15.3k items to about 1.2k-1.8k each, the press with no Full refresh.
- Per-command bytes of typed operations (1.7-2.1 MB) stay above a framework verb's (0.55 MB): the typed route's own ingress and publication, not the view.

## Files

Framework: `custody/🛂️manifest/metadata.rs`, `custody/🛂️manifest/🦀️.rs`. 2D: `canvas-gesture/🦀️.rs` and its `🧪️tests/🔬️unit/🦀️.rs`, `🎮️commands/🖱️canvas-pointer-down/🧪️tests/🔬️unit/🦀️.rs`, `✏️editor/🧪️tests/⏱️command-cost/🦀️.rs`. Hub: `🌎️hub/🧩️compositions/🏗️fem/🧪️tests/🔬️page-ingress/🦀️.rs` (`Editor` descriptor, acknowledging `drive_command`, typed law and profile).

READY FOR WASM
