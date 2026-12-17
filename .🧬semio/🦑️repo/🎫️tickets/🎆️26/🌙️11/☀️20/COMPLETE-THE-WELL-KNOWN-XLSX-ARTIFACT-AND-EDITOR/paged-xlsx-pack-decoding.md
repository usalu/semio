# Paged XLSX Pack Decoding

XLSX native binary Pack decoding now consumes a borrowed byte source through bounded OPC and XML cursors. The native typed fields, row accounting, header and revision checks, and source length ceiling follow the existing contiguous decoder. The regression uses the existing JSON fixture and a seven-byte paged source that rejects reads above 256 bytes, compares every decoded field, and rejects truncated input.

The locked repository Cargo check for the original paged implementation passed. The focused `sqlite_laws` regression could not run because its build failed in `worksheet-cells/clear-mutation.rs` with `MutationLeaf source authority failed: source is not the taxonomy canonical mutation primary`. The OPC and XLSX field walks have since been consolidated around an explicit slice/source input; an incremental locked compile is pending. The source budget check passes for all 50 XLSX and XML snapshot libraries, with XLSX base-model at 3999 active lines.

## Bounded Envelope Seam

`OpcNativeEnvelope` validates at most the caller-supplied number of envelope bytes per advance and retains the offset required by the actual decoder. Both the slice and paged XLSX Pack entries use this same validator once and begin their shared native field reader at its resulting offset. A regression covers zero and three-byte grants, mismatches and truncation.

This bounds only binary envelope validation. The OPC package and XML tree construction continue synchronously after the envelope; there is no `PagedSnapshotReceiver` for XLSX yet. The archive parent therefore continues to use the declared synchronous reference codec. A complete budgeted receiver needs resumable typed OPC/XML construction and funded retirement of partial owners; the envelope cursor is suitable as its first state.

The source-budget check passed for all 50 XLSX and XML snapshot libraries after this change. The new regression has not been run: the existing focused suite is blocked by the unrelated mutation source-authority failure recorded above.

The bounded envelope cursor now borrows its original source for its entire lifetime; subsequent advances accept only a byte allowance, so callers cannot substitute a different donor mid-validation. The regression uses complementary invalid headers to check that a valid prefix from one and a valid suffix from another cannot be combined. Both ordinary decoder paths continue on the exact source borrowed by the cursor. The 50-library source-budget check passed after this change; no heavy duplicate compile was started.

A standalone compilation executed the current envelope source against an instrumented byte reader. Grants from zero through seven matched the exact number of source reads and stopped at the six-byte body offset. Complementary corrupt sources and truncation were rejected. The full XLSX binary and Store tests remain separate.

## Bounded Mutation Receiving During Archive Hydration

Archive hydration now opts into a bounded multi-action receiver only when the cursor advertises support and the turn has at least 512 Work units plus sufficient items, depth, copy, capacity and release for the next physical action and invocation handoff. The scope lends its actual admitted Work, the child uses the nested work ceiling and at most 256 units, and a no-progress attempt falls back to the existing exact single-action path. A language-neutral admission corpus exercises the thresholds and each physical axis.

Non-opted-in cursors and small grants retain the prior exact route. The shared Record receiver enforces source identity, per-action physical demand, cumulative receipts, cancellation checkpoints, and the original effect Work ceiling; Pack-value and tagged wrappers opt in only during supported phases. No duplicate native build was started while the archive replay build occupied the host.

`repo limits` passed for both changed production files, and an independent Python evaluation passed all 10 admission cases. Rust execution and the end-to-end law remain pending the coordinated build.

The batching path explicitly reconciles the receiver’s aggregate semantic receipt with accepted construction spend, including a late failure’s already-funded progress. The test-only Pack law compares the shared wire fixture across single-step and 64/256-Work batches, checks returned copy/capacity totals, denial on item and copy grants, bounded Work, cancellation, and late-refusal progress. Its compiled result is pending the coordinated native runner.

The coordinated native runner compiled and passed all 10 Store batch admission cases. The focused DSL Pack equivalence and late-refusal law remains queued behind the shared native compiler lock.
