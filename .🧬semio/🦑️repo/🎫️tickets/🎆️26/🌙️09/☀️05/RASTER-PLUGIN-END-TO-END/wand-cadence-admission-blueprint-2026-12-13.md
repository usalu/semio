# Source-admitted scalar progress blueprint

Status: design only; no production patch or proof that arbitrary source code cannot claim a false count. The previous new-outcome fixture explores an alternative and does not prove this proposal.

## Existing boundary

The public WIT outcome remains unchanged if the scalar is consumed entirely inside the mounted native operation: an ordinary Yield descriptor already transports its admission by value and yields a borrowed admission reference. Neither the existing kind nor payload pointers change. This is an internal Rust representation change, not a promise of stable raw Rust ABI; all affected crates must be rebuilt. No new wire parser is needed for an internal Option. Public job-contract cadence parsing remains a separate requirement; the current producer discards the admitted contract and its producer must receive it explicitly. Ordinary admissions, including original-fault admission, must initialize the field to None.

The full-operation mounted owner currently accepts checkpoint progress with max(previous, applied_progress), marks a dirty transition only when changed, and then enters the common worker acknowledgement path. It can apply the identical update to Some on an admitted Yield. Existing operation-progress publication independently uses admitted progress cadence and forces terminal/cancellation transitions; terminal operations are omitted after the host effect condition clears. This does not by itself prove a new Yield will never be observed after cancellation: the implementation must preserve current cancellation priority and check cancellation at the exact semantic boundary.

## Authority and accounting

The outcome admission has private fields, but JobOutcomeContext is a public unsealed trait and admission constructors accept any implementation. The actual driver checks identity and that admission item/byte progress is no greater than the current original turn receipt; it does not establish that the submitted scalar counts actual work or that the constructor used the same context. Therefore the strong claim that external producer code cannot attach an uncredited scalar is currently false: a custom context can fabricate a receipt, and a producer with another legitimate paid item can meet the aggregate test. A new public constructor alone does not close this hole. A sound implementation needs an opaque, one-use progress-admission capability issued by the real original caller and validated in the same turn, or an explicitly documented trusted-producer contract. It must not infer validity solely from matching totals.

Quote and debit scalar-copy extent before storing Some, enforce one-short item/byte/depth/fuel and cancellation as non-mutating refusal, and include the value in original receipt rather than charging after publication. Determine the correct inline-versus-copy accounting under the actual retained-effect contract before choosing 8, size_of Option, or zero bytes. The field increases admission and descriptor representation; measure both sizes and any dependent frame quotes, rather than assuming no capacity effect. A None field must not add hidden uncharged work. Existing descriptor acknowledges once through the common path and then the original slot removes it in a separately funded step; this preserves exactly one semantic acknowledgement, not one total close step.

## Proposed contract and implementation

Schema-first declare which producer progress is scalar-only and may replace a checkpoint. Preserve every nonempty preview, Pending, replay and checkpoint payload; do not infer scalar-only from an empty payload. Thread validated cadence into the actual retained producer, not an arbitrary global policy. Under checkpoint 64 and progress 16, emit scalar at 16, 32, 48, and a normal checkpoint at 64; checkpoints still contain their full state and carry progress. Accumulate steps with checked arithmetic; do not weaken source deadlines, cancellation, ownership, or receipt qualification. Do not apply a scalar from an already closed, stale generation, or cancelled owner. Acknowledge and retire the original descriptor even when the owner ignores its scalar.

## Required real-source test

Extend maintained outcome-loan tests using the real original caller and actual descriptor, not a scheduler model: ordinary Yield/preview/checkpoint/complete/cancel/fault produce None; paid progress Yield carries Some; zero item, one-short copy, depth, fuel, and cancellation leave prior state and recipients unchanged; matching original source identity and exact per-turn debit succeed; foreign operation/generation, fake source and reused receipt are rejected. Verify yielded view identity, denied acknowledgement, exactly one successful semantic acknowledgement and funded slot removal. Mounted tests must verify monotonic progress under reversed counts, no duplicate publication, cancellation and terminal clearing, and unchanged preview/checkpoint payload/recovery. Run Wasm test with a language-neutral event fixture and an independent third-party sequence oracle, then compare mounted traces and wall time. These tests are planned, not executed.

## Current source hashes

- 🧰️framework/🔨️modules/🧵️job/📬️outcome/🤝️loan/🦀️.rs  62bf37211a45b822f5cfafc7b0dee54ae65ce9c0e7fd710f90cc79adc0dcbf8f
- 🧰️framework/🔨️modules/🧵️job/📬️outcome/📦️builder/🎟️descriptor/🦀️.rs  9506aad699a9dc1fa4c2af024212af8c414728a2e9c66a39385e7de7efe3245b
- 🧰️framework/🔨️modules/🧵️job/🚦️clock-stride-and-job-protocol/▶️drive/🦀️.rs  2506abac019d0b1cc5277d37088c855cb2a96f7b9f3a871522d1b9a9a5df7f1e
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs  535fcb77b645779819d1cadb2b172d5ded83789bcca1ce9ddba28263adf8be5c
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs  44981f9449f8e70cd625475b16984588ac40fa03f062fd1bf77c21e8ffe3bba2
