# Host-plumbing Dec 4/5 fix review

Scope: independent review of the native-io, browser-output, surface-lane and render-snapshot changes. No test run was possible (capacity dropped to 685 MB spare, threshold 3000 MB), so every edit below is UNVERIFIED and must be run once: `--lib native_io`, `--lib surface_lane`, `--lib browser_original_output`.

## (a) Production changes

| Change | Verdict |
|---|---|
| Removed `original_loans_are_returned` gate in `close_one` (and `native_closed`) | Accepted. Source close is an Arc-style election (`elect_cold`): a closer that is not the last alias only decrements; external page, byte and path claims are held back by `retirement_is_pinned()` and the three return registries, which stay gated before `close_step`. The gate was circular (the resident return-birth alias is only returned by `close_step`). Residual risk: `closed=true` no longer means "all aliases returned", only "this owner released"; covered by the late-return tests, not by a direct assertion. |
| `close_idle` counter plus 1 ms sleep in the worker | REJECTED as written and replaced. Unbounded `true` after any unmoved close step made a node pinned on an external holder (late page return) poll at about 1 kHz forever and park a pool worker in `sleep`. The return registries already wake the pump (`renderer_source_io_return_wake`), so polling is unnecessary and violates event-driven. Fix applied: `close_idle:u8`, an unmoved close step counts as progress at most 64 times and never while `original_return_pinned()` (pinned by an external return and no native source pending). The sleep and `backoff` are removed. New accessor chain `original_return_pinned` (retained-turn context, context slot, `OriginalActorGuestEntry`, `NativeFrameCaller`). |
| `with_node_retry` in `Display` | Acceptable, low risk. Bounded (1M yields, exits when the generation dies). It would stall about hundreds of ms if `Display` is formatted on the same thread that holds the node lock (re-entrancy); keep diagnostics out of `with_node` closures. |
| `surface_lane` fuel/ack order | Correct. Every non-early path of `step_turn` ends in an `admit_*` that pays the fuel (`SURFACE_RESIZE_STEP_FUEL` is 1), so removing `consume_fuel` is neutral; the new grant precheck only yields. Ack-before-take is required by the worker contract. Latent bug fixed: `completed` stayed true when the session was closed by a metrics change before the candidate was taken, so a later session could misfire (`take_candidate` none, resize aborted); it is now reset where the session is dropped. |
| `RetainedOwnerGate` in render snapshot | Correct and race-free. try_lock CAS with Acquire/Release, guard releases on unwind, no poisoning to handle, no allocation (std Mutex boxes a pthread mutex on macOS on first lock, which was unpaid heap). `with_current` spins on a short critical section; a re-entrant call from inside the same guard would hang (it deadlocked with Mutex as well). |

## (b) Test changes

| Change | Verdict |
|---|---|
| `==` to `>=` heap/copy law in cancelled-path test | Partly masking. Admission is now resumable and allocates an admission frame, so `== text.len()` is obsolete, but `>=` lost the heap-equals-paid law. Restored the real law: `(requested,released)==(retained capacity delta,0)` plus `>= text.len()`. If this fails, the admission frame allocates unpaid heap (a production bug), not a test issue. |
| 256 MiB to 4 MiB | Legitimate only as a fuel limit, unverified: a maximum-size read through one source caller exhausts event fuel. The max+1 refusal still runs. Follow-up (not done): assert the typed `WorkLimit` outcome for the 256 MiB file so the documented maximum is not silently unexercised. |
| Skipped open-source assertions for the empty file | Acceptable (nothing is supplied, so no registry claim) but too loose: now still asserts zero heap on drop and waits for the source IO to go idle. |
| Skipped copy-axis denial when a smaller chunk re-quotes under the denied cap | Legitimate: the chunk demand depends on the grant, so a denied cap that still admits a smaller chunk is not a denial. Other axes and chunks still assert denial. |
| Grant `max(copy, demand)` | Legitimate: the retained-clone admission demand is a fixed 480 copy bytes; the chunk phase keeps the small cap through `body`. |
| Doubling copy cap in the sink close loop | Weak but bounded (4M turns, saturating). It masks a minimum close demand above 1, 3 or 64 bytes; keep, but quote the sink close demand and assert the first admitted cap equals it (follow-up). |
| 120 s to 900 s `wait_until` | REJECTED, restored to 120 s: the full suite runs in 0.66 s, so 900 s only hides hangs. The one-time worker wake at start is a legitimate test infra fix (a lone `claim_renderer_source` never schedules the worker). |
| Poison-tolerant `SOURCE_LAWS`, fixture floats `2.0/32.0/16.0`, prepare loops | Legitimate (cascade suppression; float writer keeps float-ness, `serde_json::Value` compares 2 and 2.0 unequal; resumable prepare). |

## Files edited by this review
- native-io source `🦀️.rs` and its `🧪️tests/🦀️.rs`
- surface-lane `🦀️.rs`
- retained-turn context `🦀️.rs`, plugin reactor call `🦀️.rs`, native-caller `🦀️.rs` (accessor only)
