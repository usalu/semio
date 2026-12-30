# 🧯️ Procedural 3D dies on open: two extension replies share one typed command source (2026-12-26)

Source read: `/Users/ueli/.l/3f08/c/f58975f9e9af` (read only). `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`. No Rust edited, no cargo. Core `b8210ac02d7831b2`.

## What fires

- `qualify_action` (`P/🎮️command/🎟️typed/🦀️.rs:76-78`), the check `self.qualified_action.is_some_and(|old|old!=verb)` (or the catalog check on the same line; the stack offset is the shared `refused()` tail).
- Stack: `refused` ← `qualify_action` ← `capture_original_direct_tool_tag` (`command-routes/📥️staging/🚦️actions:126`) ← `handle_response_action` (`plugin-app-impl:729`) ← response receiving ← reactor turn.
- Events: `setActiveExample` (seq 7), `setContributions` (16), `toolRunStart` (21), `flowEvalTick` (24, 28, 31). At 10.09 s one turn emits `invoke-extension` req 1 (math) and req 2 (brep). `completed` req 1 arrives at 10.90 s, req 2 at 12.10 s, the actor dies at 13.08 s inside an empty turn (run 1).
- Both replies become a `flowEvalResolve` response action with its own `action` string.

## Why

`advance_responses` (`P/⚛️reactor/🔄️turn/📥️receiving/🦀️.rs:112`) steps one resident response per turn and rotates the cursor. All responses use the one `original_typed_command`, whose `qualified_action` and `action` record the first reply's string storage. The second reply is admitted to the same source because the command lease cannot separate them: `LeaseKey` is (caller binding, decoder), "one lane of the reactor" (`📣️host-event-routing/🦀️.rs:20-24`).

2D does not hit this because its graph has no two extension calls in flight.

## Proof

| experiment on a copy of the core | result |
|---|---|
| trap inside `refused` | the stack above |
| disable the verb identity branches | the next identity check fails: `typed producer changed its original action storage or factory` |
| response cursor stays on the same slot (`+1` patched to `+0`) | no death in 110 s and 60 s; math, polygon, extrude and both tessellations answer; the column renders |

The tested patch keeps the cursor always. The proposed code keeps it only while the reply is dispatching; that exact form is untested.

## Live repo

`📥️receiving/🦀️.rs` is identical in `/Users/ueli/Documents/semio`, and `handle_response_action` shows no difference. The `command_waiting`/`maintenance.extension_turn` hunk only alternates extension maintenance with queued tool work and does not serialise replies. Porting live code does not fix this.

## Fix

1. Required. `P/⚛️reactor/🔄️turn/📥️receiving/🦀️.rs:112`, replace `RESPONSE_CURSOR.set((index+1)%requests::REQUEST_SLOTS);` with:

```rust
RESPONSE_CURSOR.set(if !owner.finished&&owner.metadata.is_some(){index}else{(index+1)%requests::REQUEST_SLOTS});
```

2. Recommended, same class, not triggered in any run: UI intents use the same source on the same lane. Same file, next to `response_pending` (line 114) and `intent_pending` (line 156):

```rust
pub(super) fn response_dispatching()->bool{RESPONSES.with(|slots|slots.borrow().resident_slots().iter().flatten().any(|owner|!owner.finished&&owner.metadata.is_some()))}
pub(super) fn intent_dispatching()->bool{INTENTS.with(|slot|slot.borrow().as_ref().is_some_and(|owner|owner.intent_source.is_some()&&!owner.intent_done&&!owner.closing))}
```

and in `P/⚛️reactor/🔄️turn/📨️event-dispatch/🦀️.rs:269-270` (this file differs from live, apply by content):

```rust
    if !original_receiving::intent_dispatching(){original_receiving::advance_responses(runtime,identity,&mut *effects,cx).await?;}
    if !original_receiving::response_dispatching(){original_receiving::advance_intents(runtime,identity,&mut *effects,cx).await?;}
```

Residual risk, not examined: command ingress and task resumes use the same source; they are kept apart only by the lease, which works across lanes.

Test to add first: two completed extension requests whose response actions need several turns each; both must finish.

## Still broken after the fix (run 6, run 7)

- The evaluation never settles. The status stays `Computing 7/8 (88%)`, and from about 30 s a `toolRunStart` (previewEval, about 2 per s) and `flowEvalTick` (about 4 per s) loop runs, around 70 turns per s. 57 `previewEval` commands in 60 s. Not diagnosed.
- No `latch backing` message and no undeclared refusal in run 6 and run 7.

## Visible 3D defects

- Node positions are fine, no overlap. Port labels mix abbreviations and words (`wire`, `S`, `Vc`, `vec`, `err`); the `column-preview` node shows an empty body.
- The preview is not fitted: the column is cut off at the top. `Computing`, `Zoom to fit`/`Zoom to selection` and `Window Options` overlap.
- The values list shows correct values; its last rows are hidden under the `Utilities` and `Projection` overlays.
- The middle of the title bar (title, mode switch) is blank in the screenshot although the page text contains it.

## Evidence and tools

`🗑️generated/invariant-3d`: `run6.png`, `run1.log` to `run7.log`, the patched site copy and `core.wasm` (not deleted). `invariant-3d-prepare.py`, `invariant-3d-boot.sh`, `panic-2d-wasm.py`. Runs 4 and 5 contain `Cannot convert a BigInt value to a number`, `preview response wire lost its original owner` and an extension failure banner; the first was a bug in my logging patch, and the other two did not occur once it was fixed (runs 6 and 7).
