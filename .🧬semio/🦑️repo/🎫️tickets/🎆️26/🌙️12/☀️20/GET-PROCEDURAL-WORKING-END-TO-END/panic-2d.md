# 🧯️ Procedural 2D wasm panic: cause and fix (2026-12-26)

Source read: `/Users/ueli/.l/3f08/c/f58975f9e9af` (read only), flow host `H` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host`. No Rust edited, no cargo run.

## Cause

`H/🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building/🦀️.rs`, `publish_held_baseline` (lines 158-166):

```rust
let Some(channels) = self.previous_channels.clone() else { return };
self.apply_preview_outputs(&channels.outputs);
self.apply_export_outputs(&channels.outputs);
self.last_eval_json = build_channel_eval_json(&self.host_snapshot, &channels, &self.kind_infos);
}   // `channels` (SharedOwner = SharedOriginalStorage) dropped: assert at 📦️original/🦀️.rs:152
```

The panic is unconditional whenever this function gets past its two early returns. It is reached from line 119 when the host holds an installed baseline, nothing is dirty and `last_eval_json` is empty, which is the state of a freshly built tick host on an unchanged graph after one converged evaluation.

## Is it a consequence of the latch refusal?

No. No refusal was logged between 15.693 s and the panic at 16.555 s. The leaking function does not read the latch and has no error path; the alias leaks on the success path. A working latch does not avoid it.

## Fix (one rebuild)

1. Required. After the `self.last_eval_json = build_channel_eval_json(...)` line of `publish_held_baseline`:

```rust
        channels.retire_cold();
```

`impl<T: ColdRetire> ColdRetire for SharedOwner<T>` exists (`neural/⚙️engine/🧊️cold/🦀️.rs:41`), and `🗜️clusters/🦀️.rs:129` already retires the same type this way.

2. Same class, same file, `Err(err)` arm of `match budgeted` (line 147): `snapshot` is moved only in the `Ok` arm, so any evaluation error drops a `TreeSnapshot` (two `SharedOwner`s) and panics. First statement of the arm:

```rust
                snapshot.retire_cold();
```

3. Same class, `H/⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs:32` (`install_baseline_into`) drops both refused aliases explicitly:

```rust
            Ok(progress)=>Ok(progress),Err((error,snapshot,channels))=>{snapshot.into_iter().for_each(ColdRetire::retire_cold);channels.into_iter().for_each(ColdRetire::retire_cold);Err(error)},
```

4. Same class, same file, `capture_baseline_from`: line 54 takes two aliases before an admission that can return early (line 61, `return result.map(|_|None)`), dropping them. Move `let (snapshot,channels)=host.eval_baseline();` to directly after the `let progress=if displaced{...};` block (after line 63).

Checked on the path that runs right after fix 1 (cold tick, lines 164-179 of the baseline-tick file): `publish_held_baseline` leaves no pending publication, line 169 drains the session retirement, so the admission at line 170 has an empty root and succeeds with the 1 item / depth 1 grant; `previous` (eval_json) is retired at line 179.

Audited without a finding: `FlowEvaluationWork` owns and retires its aliases; `🗜️clusters` retires `channels` and `kind_infos`; `install_kind_infos` elects and takes the value; `baseline_publication_step` only overwrites emptied slots. The audit covers the clone and alias sites of the flow host and the procedural plugin, not every `SharedOriginalStorage` user in the binary (74 drop functions). Not audited: callers that drop the `FlowHost` returned by the `Err` of `flow_host_with_session(_cold)`.

Tests to add first: a host with an installed baseline and empty `last_eval_json` evaluates an unchanged graph; an evaluation that returns `Err`; `capture_baseline_from` with a refused admission.

## Event order (run 1, seconds after page start)

| t | event |
|---|---|
| 1.8-2.3 | `activate` (r1), activate turn (r2), `instance-open` (r4), lifecycle ack |
| 2.7-3.1 | command pages, `surface-visible` for windows and panels, patch acks |
| 3.6 | command seq 34 in 34 pages |
| 7.111 | first refusal `original latch backing must be admitted before mutation` (24 in total) |
| 15.693 | last refusal |
| 16.00 | `flow-extension-draw` requests 11 and 12 (r630, r632) |
| 16.004 | r631: command seq 150 `toolRunStart` (previewEval, generation2d-main) |
| 16.045 | r634: `completed` req 11 |
| 16.457 | r646: command seq 151 `flowEvalTick` generation2d-preview |
| 16.503 | r649: command seq 153 `flowEvalTick` generation2d-generate-preview |
| 16.549 | r652: `surface-visible` framework.section.measures |
| 16.555 | panic inside r652: the maintenance pump steps a retained flow tick |
| 16.556 | `original-producer-held`, r652 and r653 fail, `trap`, actor disposed |
| 20.96 | `flowEvalResolve` fails: `no actor for instance 1` |

r652 is only the turn that carried the pump; the failing work is a queued `flowEvalTick` (seq 151 or 153, not distinguishable from outside). A second run had not panicked by 17.5 s when it was closed, so the time varies.

## Wasm stack mapping (core `80ecfe11a22cb055`, function index, innermost first)

| index | function | evidence |
|---|---|---|
| 336976 | `Drop for SharedOriginalStorage` | references location `📦️original:152:62` |
| 306313 | `publish_held_baseline` (inferred) | `alias()`, derefs, two apply calls, JSON builder, one alias drop |
| 292204 | `evaluate_cold_step_observing` | locations `evaluation-steps:138/143` |
| 292279 | `tick_cold_preview_with_seeds` | locations `baseline-tick:162-173` |
| 226177, 226632 | procedural 2D retained flow-eval command | `generation2d-flow-eval-*`, `retained-commands:505` |
| 227191 | retained command job step | `retained-command-job:504-556` |
| 214062, 10347, 5281 | maintenance pump, cleanup pumps, reactor turn poll | location strings |

The full stack is the `[panic-stack]` entry in `🗑️generated/panic-2d/console.log`.

## Other 2D defects seen

- Demo nodes overlap. Not Rust layout code: `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio` places centres at x = 40, 120, 240, 360 while the painted widths are about 86, 117 and 127 px, so `Width`/`rect` overlap and `rect`/`outline` touch (wires loop backwards). Proposal: `layout={ outline={x=330 y=-40} preview={x=490 y=-40} rect={x=170 y=-40} slider={x=20 y=-40} }`. Check the other examples and whether this asset is compiled into the component.
- Evaluation is slow or stalls: still `Computing 3 of 4` at 17 s for a 4 node graph. Possibly aggravated by the latch refusals; measure again after the rebuild.
- Preview shows `Empty canvas` while computing; the label is hard-coded English (`📺️renderer/.../🖌️canvas2d/🖼️scene-nodes-and-image-upload/🦀️.rs:341` and `📐️Canvas2dHost/🗂️layers-session/🟦️.ts:619`).
- After the panic the preview rectangle is tiny, unfitted and near black on the dark background, and a banner blames `flow-extension-draw`. The banner follows from the dead actor (`readScene request 11 failed ... disposed`): a dead guest is reported as an extension failure.

Not exercised: Generate mode, Viewer, editing and export, because the actor dies within seconds.

## Reproduce

Copy the trial site, patch its shard worker to log messages (and update its byte size in `🔣️site.json`, else boot refuses), serve with `site-serve.py`, drive with `panic-2d-browser.mjs <steps.json> <log>`. `panic-2d-wasm.py <core.wasm> <index>` names functions of the stripped core.

## Left behind

`🗑️generated/panic-2d` still holds the site copy, the 230 MB `core.wasm`, logs and helper scripts: the cleanup command was denied.
