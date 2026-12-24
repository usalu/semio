# ⏱️ Where the guest time of one edit goes

Measured from `🗑️generated/acc/a/add.trace.json` (three "Add Material", development build, `opt-level "s"`, debug assertions on) and `arm.trace.json` (tool key), recorded by bim-browser with the CPU profiler and tracing on, so absolute times are somewhat inflated. Function names come from body matching (`🗑️generated/acc/names.json`); labels with many candidates ("~2484") are ignored.

## The assumption was wrong

"156 turns of about 5 ms" was an average. Over the whole add trace: 460 crossings, median 0.4 ms, 400 of them under 2 ms. Merging turns would save about 1 ms per crossing.

| Window | Guest turns | Guest ms | In polls of 8 ms or more |
|---|---|---|---|
| first add | 32 | 506 | 7 polls, 466 ms |
| second add | 28 | 278 | 4 polls, 240 ms |
| third add | 28 | 331 | 4 polls, 285 ms |

The long polls are the command-ingress page and its next two continuation polls (about 70, 70 to 145 ms). They ignore the 8 ms quiet slice.

## Cost follows the command page size

| Command page | Guest time of its three polls |
|---|---|
| 105 B | 1 to 2 ms |
| 695 B (`analyseModel`) | about 58 ms |
| 895 B (tool key) | about 81 ms |
| 2100 B (`hostEvent`, `createEntity`) | about 215 ms |

About 100 µs per byte. A tool key takes the same path, so one fix helps every command.

## What runs in those polls

Eleven long polls of the three adds, 1015 ms sampled. Shares overlap with the own-time rows.

| Part | Share |
|---|---|
| retained clone of the `ViewModel` (`ViewModelRetainedCloneRows::drive`) | 31% |
| stepped native decoding of the command (`NativeDecodeControl`, `NativeReceiveSlot` of strings) | 27% |
| the app's own dispatch (`DispatchCtx`) | 8% |
| own time: work accounting (`RetainedAllocationEffect::remaining_work_units`, `physical_work_units`, `performed_since`, work loans) | 18% |
| own time: retained clone cursors | 15% |
| own time: digests, allocator, memcpy/memset | under 0.5% together |

So it is not the registry, manifests, descriptors, digests, snapshot encoding, lazy tables or buffer zeroing. Nothing is one-time: repeats cost the same per command. The first add is dearer because it runs two commands.

## The first add sends two commands

`hostEvent` is the window blur (or lost capture) that `windowHostEventHandlersV1` forwards when the click moves focus from a window to a panel. It carries the full view state, so it costs a full command (about 215 ms) before `createEntity` starts. It exists to end an open gesture in the blurred window. Sending it only when the guest holds an open gesture, or not making it cost a command, halves such a click. This needs a guest-published fact and belongs to the pointer and keyboard owner (ShellHost). Not changed.

## Crossing by crossing, per command

| Stage | Crossings | Guest ms |
|---|---|---|
| command page | 1 | 70 |
| continuation polls (`command-pending`) | 2 | 70 to 145 |
| 105 B follow-up commands and their idle answers | many (89 in the whole trace) | under 2 each |
| refresh: one `surface-visible` per surface, one per crossing | 4 to 5 per refresh, several refreshes | under 4 each |
| patch acknowledgements, messages | a few | under 2 each |

## Fixed (TypeScript, live and in `~/.frz/planb/src`)

The shard worker now polls a held command (`command-pending`, nothing else in the answer) itself instead of returning to the shell, unless the crossing offered a command page. This removes two shell round trips per command, a few milliseconds. It does not shorten the guest polls. Files: `🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/{📨️message-handler,🚦️request-beats-and-drive-pacing}/🟦️.ts`, `🎭️actor/🖼️wire-turn/🚚️more-work-drive/🟦️.ts`, `📺️renderer/🧑‍🎨engine/🧪️tests/🚚️more-work-drive/🟦️.ts`. Test: 34 pass, 1 fail. The failing case ("counts every host message ...") checks statement order in the message handler that this change did not touch.

## Shell tracing overhead

`publishShardWorkerTurnSpans` and `performance.measure` run always, but their 245 to 400 ms are the price of recording under tracing. Outside it, one measure with this detail takes 1.7 µs in Node (not measured in Chrome), about 3 ms per edit. Not changed, because the probes read these entries.

## Rust: no patch yet

The cost is spread over the generated retained decode and clone machinery and its accounting. There is no single wasteful call to remove, and nothing can be compiled or profiled natively now. Candidates, in order:

1. Send fewer view-state bytes with a command (shell). Needs the per-field sizes (asked from bim-browser) and a check of which fields command handlers and the later re-render read.
2. Do not clone the decoded `ViewModel`: hand the decoded original on (31%).
3. Decode and copy a bounded payload (for example up to 64 KiB) in one accounted step instead of one step per field (decode, clone and accounting together are most of the rest).

## Cost per field: cause and patch (view-copy-1223.patch)

Status: not compiled, not run. `git apply --check` passes on the live tree. The files it touches are identical in the snapshot 66865e6e7f55 and in ~/.frz/bim, so the same patch serves all three.

### Cause (read from source)

- A view is copied by a cursor that performs one protocol turn per state change of every field: bind, box birth, child bind, reserve, copy, publish, take, close. Each turn re-enters the nesting from the root and opens an effect, a reply scope and the work accounting on every level. The cost is per field, which matches the measurement that fewer view fields, not fewer bytes, made a tool key faster.
- Quotes recurse more than once per level. `OptionCursor` and `BoxCursor` answer `advance_selection` with the trait default (demands plus work), and their `advance_demands` itself asks work and then the child again: three child quotes per optional or boxed level, so 3 to the power of the nesting depth. The derived record cursor asks demands and work separately.
- Debug assertions are not the multiplier on this path: the code read has no per-turn walk inside `debug_assert!`. The share of a release build is not measured.
- Hot leaves with a unique name are all accounting: `RetainedAllocationEffect::{remaining_work_units, physical_work_units, with_invocation, performed_since, reborrow, performed}`, `InvocationProducer::drive`, `OriginalWork::{prepare, commit_retained}`, `OriginalWorkLoan::settle_partial`. They are small; they are hot because of the call count.

### Patch

1. Both view copy sites (surface refresh, view capture) copy a view that fits one body grant as one accounted chunk: copied bytes and retained capacity are the exact heap bytes, fuel is one unit per value. A larger view, a short grant and cancellation behave as before. Ordered maps are shared by both paths.
2. `OptionCursor` and `BoxCursor` answer a selection with one child quote.
3. The record cursor takes one selection instead of demands and work (all derived records).

### Laws and measurement

- `view-copy-extent`: the extent equals the bytes a native copy allocates (view-model crate, small).
- `original_manifest_surface_read_law` / `..._binding_read_law`: a view with 300 tree rows takes the same number of copy turns as one without.
- Benchmark: the same two laws print time, turns and bytes for decode and copy (`--nocapture`). For the before figure apply only the metadata-tests hunk; its turn-count assertion then fails after printing.
- The patch adds the `#[test]` callers `a_surface_view_read_copies_in_one_turn` and `a_bound_view_read_copies_in_one_turn` (crate that holds metadata.rs, feature `original-actor-context-testing`); the two laws had no caller before.
- Not covered by a law: the quote change for Option and Box.

### Not in this patch

- Decode (about 110 of 590 ms): same per-field pattern in the native receiving machines; needs a chunked decode of a bounded value, a larger change.
- Retiring views (part of 50 ms): ordered maps must go through the retirement protocol, so a native drop is not allowed.
- Copies of other retained values (23 % total, 118 of 137 ms is below the view copy).

## After review: three stacked patches

Apply in this order: view-copy-1223, decode-chunk-1223, retire-chunk-1223. The stack applies to the live tree and is byte-identical for the snapshot and ~/.frz/bim. Not compiled, not run. These notes replace the earlier "Status", "Laws" and "Not in this patch" lines.

- Review findings (view-copy) fixed: rows are walked only after the flat row slices fit the body grant; the path is chosen once per view, and a turn that does not pay copy bytes, capacity and fuel takes the stepped cursor instead of waiting.
- decode-chunk: a view of at most 256 KiB is decoded in one turn with the existing unstepped decoder (`decode_wire_value_with_options`, caller's limits: depth, allocation, length) and `ViewModel::from_value` (partial values are guarded by the derive). Any refusal leaves the bytes untouched and the stepped machines run, so codes and positions are today's. An input the unstepped decoder accepts and the stepped one refuses would be a difference; none was searched for. Covers the view only, not command arguments or command pages.
- retire-chunk: a displaced view that fits the grant is retired in one turn with `FromValue::retire_decoded`, which retires ordered maps natively. Released map pages are not counted in `release_bytes`. The source value tree of a decode needs no retirement in the chunk path.
- Serializing and publishing: the Option, Box and record quote fixes do not reach it. The pack encoder keeps a flat frame stack and its quote functions read the current frame; no multiplier of that kind was found there. Unchanged.
- Laws: copy extent equals allocation, chunked retirement releases the extent (view-model crate); same copy and decode turns at 0 and 300 tree rows (metadata tests); Option/Box quote visits grow linearly (retained-clone contract tests). The record quote has no law of its own.

## Round 18 review: only view-copy goes into the build

`view-copy-1223.patch` was accepted and stands alone. The other two are held (renamed to `.patch.held`, do not apply):

- decode-chunk accepts input the stepped machines refuse (unknown keys, duplicate keys, non-minimal varints), breaks the existing law that each turn's heap equals its receipt and two metadata laws, and can exceed a turn on hostile input. It needs a strict decoder with exact allocation accounting, a much smaller threshold and updated laws.
- retire-chunk retires ordered maps of any size in one turn without charging their entries or pages, so the receipt law fails for unshared maps. It needs a bound on the maps, charged page bytes and a law with non-empty unshared maps.

## Rework of decode and retire: what reading the stepped machines shows

Read only; no action counts or per-action times were measured.

- No multiplier like the clone quotes was found in the receiving machines. A nested record field plans its child once per plan (`field_plan` to `plan_field_stage`, stage 1); only the work quote recurses twice, so the cost per action grows with the square of the depth, and a view is about four levels deep.
- The stepped machines already run without returning to the host. `NativeReceivingOriginal::advance` loops over resident actions while grant and work admit (the turn grant allows 64 items), the intrinsic parser batches up to 1024 micro-steps (an allocation ends a batch), and `step_slice` repeats both inside one turn.
- What is left is a fixed cost per action: four plans, one authority drive, one work receipt. Lowering it means fewer actions per field, that is new fused actions in `🏗️record-machine` (and list and map), for example reading and placing a scalar leaf (actions 25 and 13) at once, or a run of consecutive scalar leaves. This changes the protocol core and its recovery routes, so it needs a compiler and an action count before and after.
- Retiring displaced views is already one map entry per step, all charged, repeated within the turn by `step_slice`. Only one effect for a run of steps would lower it (as the parser does); the gain is unknown until counted.

Order for the next build, once the machine is free:

1. Count actions and time per action for a view with 0 and 300 tree rows (extends the printing laws).
2. Record the differential baseline on the unchanged machine: for each hostile input the outcome (view, or refusal code and position). Cases: unknown key at each level, duplicate key, non-minimal varint in count, length and number, trailing byte, truncation at every offset, depth at and above the limit, list count far above the input length, wrong type per field, invalid UTF-8, repeated symbol reference to one long string.
3. Fuse actions, run the same corpus, require identical outcomes and receipts equal to the heap on every turn.

The view payload is the cheaper lever: leaving out the library's scroll state took a tool key from 207 to 94 ms (bim-browser). Not sending it while the library is closed is a shell change.

## Ranking for the next build (turn data of 05:57, phase shares of browser-findings-1223.md)

The TSV gives time per crossing, not per phase; the phase shares come from the earlier CPU samples (taken before the tree state fix).

| | Add (ms of 588) | Undo (of 458) | Tool key (of 188) |
| --- | --- | --- | --- |
| decode | 109 | 92 | 27 |
| retire | 50 | 44 | 18 |
| publish | 50 | 23 | 10 |

1. Decoder. Largest of the three for add, undo and the tool key (27). In the TSV a command is a page turn of 21 to 31 ms and continuations of 39 to 45, 8 to 9 and 48 to 100 ms; the first three fall before any execution effect or patch is complete.
2. Retiring. Second in all three actions (tool key 18).
3. Publishing. Last. The turns that carry patches before the result shows take about 7 ms.

The 71 ms lead of one tool key trace is disproved: a single profiler sample across a thread pause; three new traces with 18 key presses show 0, 0 and 0.3 ms in that function (bim-browser).
