# 🔎️ artifact_validate: BUDGET_EXCEEDED "printing the note.document document reached its codec budget"

## Cause
- Producer: `print_mirror_verdict` (`🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs`) maps DeadlineExceeded, FuelExhausted and Cancelled of `codec_print_mirror_observed` to that fault.
- The interpreter's `OwnedDeadline::Original` compares the process clock reading with `deadline_us` as an ABSOLUTE value (`original_deadline_at`: `now >= deadline_us`). `headless_codec_budget()` passed the class's relative 150 s (`codec-budget-classes.json`, interpreted) as `deadline_us`, and the hub constant `GUEST_CODEC_BUDGET` passed a relative 30 s the same way. Both are therefore already expired once the process is older than 150 s (30 s), and the call dies on its first deadline check without running the guest. Every other headless budget (`headless_budget`, `self_issued_budget`) issues `now + wall`; the codec classes were the exception.
- This is NOT the hydration stall: validate's codec path runs a pure `codec.print-mirror` on a throwaway origin instance, no document load. It explains why fresh servers pass (validate 10.6 s on a fresh note, 43.9 s cold on the old `e2e-note-1`, both live today) and a long-lived MCP session fails. The wall was also never scaled with the input.
- Separate and expected: `artifact_export` of a note still fails live (INTERNAL, "document archive load made no progress ... phase=HydrateParent", 104 s). That is the document-load hydration stall (T/🔎️note-hydration-stall.md, T/🔎️hydration-fold-handoff.md), owned by another agent; export loads a document into a guest, validate does not. Same fault class as the `framework.commitCheckpoint` load stall reported by the coordinator, not the validate budget.

## Fix
- `codec-budget-classes.json` v2: each class declares `deadlineMicroseconds` plus `deadlineMicrosecondsPerInputByte` (hub 0, interpreted 100). Wall = now + fixed + perByte * input bytes, issued at call start.
- `guest-document-codec/🦀️.rs`: `headless_codec_budget(input_bytes)` and `codec_class_budget(class, input_bytes)` issue the budget through the new `semio_plugin_host::issued_codec_budget(fuel, wall_us)`; every call site passes its pack/spr/ops/envelope/payload length (0 for hash/schema calls).
- `🔌️plugin/🖥️host/🧬️component-codec/🦀️.rs`: new `issued_codec_budget`; `OwnedComponentDocumentCodec` (hub trusted catalog route) now uses it instead of the bare constant. Re-exported from `🎭️guest-runtime/🦀️.rs` and `📦️packages/🦀️rust/🦀️.rs`.
- Component guest not involved: no note/gis component rebuild is needed for this fix (gateway rebuild only).

## Tests
- Fixture `🌉️mcp/🏠️workspace/🗂️guest-document-codec/🧪️tests/🧫️fixtures/codec-budget.json` (4 rows: class, input bytes, wall).
- Rust `codec_budget_vectors_match_the_class_arithmetic_and_survive_process_age` (replaced the old fixed-deadline test): checks fuel, the wall arithmetic against the class JSON, and that the deadline is issued relative to the clock reading.
- NOT RUN: `repo test-rust` failed on the unreadable tool registry (cargo entry in `🔨️modules/🏃️process/🧰️tools/🔣️.json`, run `repo tools setup all`), and `repo run @semio-tech/framework-os-mcp-rs:build` ended exit 7 after 8406 s in the graph-slice capacity queue. Third-party oracle: none (pure arithmetic over a JSON class table).

## Live
- Pre-fix, current binary: `🧪️flow-validate.jsonl` (create, validate ok 10.6 s, export INTERNAL hydration stall), `🧪️flow-validate-old.jsonl` e2e-note-1 validate ok 43.9 s. The fault needs a gateway process older than 150 s; to confirm after the rebuild, run validate in a flow after a `sleep`-style wait (>150 s) of an earlier call, or against a long-lived session.
