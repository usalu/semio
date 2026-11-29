# 🧯 Open File terminal fault trace (2026-11-29)

Symptom (journey run 2026-11-28, `en: open the two-page fixture`): `natural-file.import-and-retirement-failed: original-turn.native-return-refused: semantic: interactive-job.app-owned-output: job-session.terminal-fault`.

## Chain

| Code | Origin |
|---|---|
| `job-session.terminal-fault` | fixed worker fault page, `🧰️framework/🔨️modules/🧵️job/📬️outcome/👷️worker/🦀️.rs:4`, published by `publish_original_fault` in `🧵️job/👷️worker/🎟️authority/🦀️.rs:268-273` when `fault_pending` |
| `fault_pending` | sustained overrun (`🎟️authority/🦀️.rs:280-283`) or step-sequence overflow (`:275`) |
| sustained overrun | `⏱️trace/📒️overrun-ledger/🦀️.rs:25` `SUSTAINED_OVERRUN_QUARANTINE_STEPS = 4`, `admit()` `:68-87`: four consecutive steps with wall time ≥ `INTERACTIVE_STEP_CEILING_US` (8000 µs, `⏱️trace/📏️ceilings-and-diagnostics/🦀️.rs:9`); a clock fault is terminal too (`🐕️timers-and-watchdog/🦀️.rs:71`) |
| `interactive-job.app-owned-output` | fallback wrapping undecodable fault bytes, `👷️job/🩺️typed-operation-faults-and-raw-input/🦀️.rs:11,41` |
| `original-turn.native-return-refused` | `🎭️actor/🎟️retained-turn/🟦️.ts:81,201`, prefixed by `🌉️component-bridge-source/🟦️.ts:134-135` |
| `natural-file.import-and-retirement-failed` | `openNaturalFileOwnerV1` in `…/🧾️transfer-checkin-tutorial/🟦️.ts:121-143`: import failed and the instance retirement threw as well |

## Reading

The quarantine is a wall-clock rule: four consecutive interactive steps of at least 8 ms each end the session, independent of document size. A two-page open on a host busy with concurrent cargo builds can cross it, so the failure is a step-size/load sensitivity, not a PDF decoding defect. The earlier thesis quarantine (`nov28-verification.md`) is the same ledger.

Open question for the fix: which natural-file import step exceeds 8 ms on a two-page file. A step that does unbounded work per turn must be sliced so every step stays under the ceiling regardless of host load; the ceiling itself is the interactive contract and stays.

Recent changes on the path: worker `🦀️.rs` and `🚪️admission/🦀️.rs` (2026-11-29 13:17), natural-file `🦀️.rs` (2026-11-29 00:15), transfer-checkin TS (2026-11-29 02:23), bridge TS (2026-11-28 20:40), authority `🦀️.rs` (2026-11-28 22:15).
