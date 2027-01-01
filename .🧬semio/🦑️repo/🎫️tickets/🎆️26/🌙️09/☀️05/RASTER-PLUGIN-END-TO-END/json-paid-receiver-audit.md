# JSON paid-window receiver audit

The missing receiver source under the borrowed paid-window directory had been declared and re-exported by the JSON root, but no source for it was found by the parallel donor search. A read-only scan of Rust files under the JSON package on this checkout found no reference to JsonPaidGrammarReceiver or JsonPaidReceiveStep after the root's removal of the dangling declarations. This scoped scan does not establish that no external client ever used those names. The parent owns the declaration removal; this audit adds no replacement or stub.

## Existing independently owned receiving

The JSON source at 📥️decode/🧳️receiving/🦀️.rs implements OriginalJsonReceiving, which remains exported from the JSON root. It owns retained source bytes, a grammar cursor and its native receiving and projection state. Its parse phase supplies the retained source to the cursor under the original controlled effect and records failure and receipts. Its close sequence retires the nested projections, parser, source and associated authority; its drop invariant requires a terminal empty owner. This route does not use either paid-window helper to assemble the absent receiver. The declaration removal does not itself remove this receiving implementation. This is a source audit, not a runtime proof.

## Paid-window lifecycle constraints

The surviving paid-window 🧭️token/🦀️.rs quotes source-bound lookahead and requires the paid window to cover the source access. It checks a fresh effect, bounds each turn, restores the prior bulk limit, and hands number processing off through JsonPaidTokenTurn::NumberHistory. The surviving 🔢️number/🦀️.rs validates the same source identity and ordered completed history windows, bounds numeric history to 1,200 bytes, and can request history or yield when the funded turn is insufficient. It likewise restores the original bulk limit. These modules remain independently exported; their existence does not constitute a complete receiving owner.

The controlled-and-borrowed bridge paged sink (🎛️controlled-and-borrowed-bridge/🫗️sink/📦paged/🦀️.rs) is a paid output owner, not a donor for a grammar receiver. Its cancellation, retirement and terminal drop invariant illustrate the custody discipline but cannot supply the missing input implementation.

A future input owner would need to retain the source witness and parser across bounded token and numeric turns; obtain and validate each quoted source window under the original grants; preserve history and pending state across yields; provide typed failure and cancellation; and fund handoff and retirement of every retained owner before terminal drop. It would also need neutral tests for tiny grants, range and witness rejection, numeric-history replay, cancellation at every retained state and complete retirement. No such interface or implementation is inferred from the missing declaration.

## Verification

Read-only source and reference inspection only. No compiler, test, or native job was started for this audit. The missing donor finding was reported by the coordinating worker; it is not an independent exhaustive repository-history proof.
