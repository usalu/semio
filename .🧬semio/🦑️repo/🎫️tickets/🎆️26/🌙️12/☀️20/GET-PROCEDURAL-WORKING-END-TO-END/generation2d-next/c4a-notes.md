# 🚚️ Step 4a: raw-bytes extension lane (patch only, not applied to the live tree)

`F` = `🧰️framework/🔨️modules`, `O` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

Patch: `c4a-binary-lane.patch`. Apply with `patch -p1 -F0` at the root. It is in no apply script.

## How requests travel today (read from source)
- Guest to host: `Effect::InvokeExtension.request_json: String`. The WIT payload is already a `pack` (bytes); the host converts it with `from_utf8_lossy`.
- Host to extension component: already raw bytes both ways. `Event::Request.payload: Vec<u8>` in, `RequestOutcome::Ok(Vec<u8>)` out. The browser `handle.invoke` takes a `Uint8Array`.
- Only the guest-requester path is JSON: `settle_extension_answer` demands UTF-8 JSON. The design sends bytes host to component only, so the lane is a host-side door. No WIT or `Effect` change.

## What the patch adds
| where | what |
|---|---|
| `F/🎠️kernel/🔀️extension-routing` (schema, fixture, Rust, TS) | frame `u32le header length, JSON header, body`; body ≤61 440 in (header ≤4092, so a full frame is exactly 65 536), ≤1 MiB out; `settle_extension_lane_answer` (no UTF-8/JSON demand) |
| `O/🔌️plugin/🧩️extension` runtime | reserved capability `extension.lane.probe`: `{"answerBytes":n}` answers `{"received":m}` plus `n` bytes, charged to the turn grant |
| wgpu `ProgramBridge` | `invoke_extension_lane(instance, extension, capability, frame)`; `invoke_answer` now shares its exchange |
| browser `🏛️ShellHost/🔌️extension-runtime` | with runtime diagnostics on, `globalThis.semioMeasureExtensionLane` |
| tests | shared frame fixture (Rust laws, TS against Node `Buffer` and Ajv), harness over a simulated clock, guest probe law |

## Turn grant: not proven to carry 1 MiB
The answer is one allocation and one `Respond`, so ONE turn needs `maximum_copy_bytes` and `maximum_capacity_bytes` of at least 1 048 576 + 4 + header.

| source found | value | is it the extension turn's grant? |
|---|---|---|
| browser `F/🖼️canvas/🧵️renderer-work/🔣️stock.json`, per operation | 2 GiB | cumulative stock; not traced to one turn |
| native `JOB_REPLAY_STEP_GRANT` | 8 MiB | job replay steps; `Exchange` turns not traced |
| self-issued grant (browser bundle, codec) | 64 MiB | other paths |
| patch 14a "waits for 8 KiB" | unchecked (`14-notes.md`, open point 3) | |

A short grant is not silent: the probe fails with `extension.lane-grant` and prints both numbers. Then either raise that turn's copy and capacity to at least 1 MiB + 4 KiB, or have the component build the answer over several turns (the one reservation still needs 1 MiB of capacity), or lower the answer ceiling before step 4.

## Measure
1. Apply, rebuild the extension components (the probe is guest code) and the app.
2. In the served browser app set `localStorage.SEMIO_RUNTIME_DIAGNOSTICS = "1"`, reload, run one flow evaluation that calls an extension.
3. In the console: `await semioMeasureExtensionLane()`.

It feeds 100 MB in (60 KiB chunks), reads 100 MB out (1 MiB answers) and aborts 20 full answers at staggered moments. MB is 10⁶ bytes.

| report field | pass | `failures` entry |
|---|---|---|
| `inMegabytesPerSecond` | ≥ 20 | `in-throughput` |
| `outMegabytesPerSecond` | ≥ 20 | `out-throughput` |
| `worstProgressGapMs` | ≤ 250 (4×/s) | `progress-gap` |
| `worstCancelMs` | ≤ 100 (abort to settled call) | `cancel-latency` |

Pass means `failures` is empty. A thrown `extension.lane-grant` is a fail. `worstCallMs` is reported only.

## Limits and findings
- **Not measured by the harness:** "no turn over 8 ms" (turns are not visible through `invoke`; use the hop trace), decoding, memory.
- **No native measurement command.** `invoke_extension_lane` has no caller until step 4; the MCP router has no lane door.
- Browser calls to one extension actor are serialised (`serializeCommandIngressForActor`), so "several in flight" only queues them. The harness asks for 4.
- Probe cancel latency covers one-turn answers; a real decoder's long turn is not covered.
- Seen while reading, unverified and untouched: native `deliver_extension_completion` sends the answer as one unpaged `Event::Completed`, while the browser pages at 64 KiB. The lane does not use it.
- Not in this patch: `writeContent`, `readContent`, `releaseContent` (the design lists them under 4a).

## Checked, and not
- The patch applies with `-F0` on stack A + c1 + c3 in scratch, and passes a dry run on the live tree.
- The TS lane tests pass standalone (vitest, 2 of 2) and `tsc --strict` is clean on them and the kernel module. The other TS edits are not type-checked.
- Rust: careful reading only. Not compiled.
- Not run: cargo, repo tests, taxonomy check for the new folders, schema index regeneration (one line added by hand).

## Review (second reader, 2026-12-23)
Careful reading against the live sources. Nothing compiled.

### Turn grant: the browser carries 1 MiB (supersedes "not proven" above)
The extension request actor is a shard actor with a kernel admission, not a self-issued one:
1. `ShardClient.originalWorkStock` is `rendererOriginalWorkStock()`; each admission draws `stock.json` `operation` (2 GiB per byte axis).
2. `createActorApi` issues each turn with `grant` = the operation's whole remaining stock, and `originalContextBudgetWit` sends the same as `retainedPolicy`.
3. Below a quarter the source draws a successor (`🔁️succession/📋️policy.json`).
4. In the guest nothing narrows the copy or capacity axis before `extension_invoke` (the typed-operation turn reserve holds items and release only; the mounted close policy narrows only retirement).

The 1 MiB ceiling stays. The `extension.lane-grant` fault stays as the runtime check. The native grant is still untraced (no native caller).

### Fixed in the patch
| finding | fix |
|---|---|
| The probe allocated the answer twice (`vec!` plus the frame), and a refused allocation would abort the guest | one buffer, `try_reserve_exact`; typed fault `extension.lane-memory` |
| The harness passed `cancel-latency` with 0 ms when no abort landed before its call settled | new failure `cancel-unexercised` |

### Read, no fault found
- Rust signatures and visibility: kernel lane functions, `exchange`/`invoke_lane` and their `cfg`, the probe, the guest law and the dependencies of its test host (`🧲️tests-06-2`).
- No WIT, `Effect` or trait change, so there are no host bindings or implementors to update.
- Framing and caps: a full request frame is 61 461 B with the probe header; the answer is below the 8 MiB host-answer ceiling.
- No file overlap with stack A or stack B (3D, 2D and flow patches).

### Open
- A 1 MiB answer is one contiguous guest block, above `GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES` (64 KiB), whose rule covers per-turn guest paths. The probe fails typed; a real decoder in step 4 should either page its answer or lower `EXTENSION_LANE_ANSWER_BODY_BYTES` to 61 440.
- A cancelled call that had already started stops only at a turn boundary, so the probe's cancel latency is one turn.

### Checked after the fix
- The rebuilt patch applies with `-F0` (dry run on the live tree).
- The patched harness was run with `node` over a simulated clock: empty `failures` when fast, `cancel-unexercised` when no abort fires. No repo test, cargo or `tsc` run.

## Rewrite: leaf by leaf (2026-12-23, replaces the single 1 MiB answer above)
Decision: the 64 KiB contiguous limit stays. Everything above about a framed 1 MiB answer, its grant and the old report fields is obsolete.

### Wire today
`Effect::Respond` is one per request and carries one `list<u8>`; the host takes the first one and the guest drops the invocation. So the lane pages: **one extension call per 64 KiB leaf**. No WIT or `Effect` change.

### Cost per call
- One `Event::Request`, then empty turns until the `Respond` (the retained invocation advances in steps: answer, source close, retirement). Turns per call were not counted.
- 16 calls per MiB, 1 526 per 100 MB. 20 MB/s needs a mean leaf call of at most 3.3 ms; calls to one browser actor are serialised. The report gives `meanLeafCallMs`.
- Delivery size does not change the number of calls. 1, 4 and 16 leaves differ only in how often the consumer gets data (and what the host holds), so expect equal throughput. A faster lane needs a multi-part respond in the request protocol.

### Protocol
| part | shape |
|---|---|
| request | frame as before (`u32le`, JSON header, body ≤61 440); the header says which leaf |
| answer | the raw leaf, ≤65 536 B, no frame; a short or empty one ends the answer |
| delivery | `collectExtensionLaneDelivery` (TS), `ExtensionLaneDelivery` (Rust): a list of leaves, never joined; ceiling = requested, at least 1 leaf, at most 1 MiB |
| cancel | read between leaves (and in the browser between turns) |
| probe | `{"answerBytes":n,"leaf":k}`: leaf `k` of `n` bytes; `n` = 0 answers the received body length as `u32le` |

The guest probe allocates one leaf per call. The native host is `ProgramBridge::invoke_extension_lane`.

### Measure
`await semioMeasureExtensionLane()` as above. It feeds 100 MB in once, then for 1, 4 and 16 leaves reads 100 MB out and aborts 20 deliveries. Report: `inMegabytesPerSecond`, `meanLeafCallMs`, `deliveries[]` (`megabytesPerSecond`, `worstProgressGapMs`, `worstCallMs`, `worstCancelMs`, `failures`), `ceilingBytes` (largest passing size, 0 if none), `failures`. Set `EXTENSION_LANE_DELIVERY_BYTES` from `ceilingBytes`.

### Open for step 4
- The probe is stateless. A decoder has to keep its answer leaves in the guest between calls and needs a release on cancel (`releaseContent`, not in this patch).
- The native exchange re-activates an extension after a failed call; a stateful answer would be lost mid-delivery.

### Checked, and not
- `-F0`: applies on a scratch copy after c1 and c3, and passes a dry run on the live tree (same 12 files). The patch now needs c1 (the TS test imports the content tree).
- Scratch copy: the TS lane tests pass (vitest, 4 of 4), `tsc --strict` clean on the test and what it imports.
- Rust: careful reading only, not compiled. The `ShellHost` hunk is unchanged and not type-checked. No cargo or repo test run.
