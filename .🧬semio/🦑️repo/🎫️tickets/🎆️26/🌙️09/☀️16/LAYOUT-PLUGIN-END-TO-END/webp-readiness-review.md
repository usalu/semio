# Staged VP8L Production Readiness Review

The standalone `webp-lossless-stage.local.rs` remains ignored, uncompiled and unwired. Sharp confirms the shared fixtures' expected pixels; this is not execution evidence for the Rust decoder. The candidate handles VP8L only; lossy `VP8 `, animation (`ANIM`/`ANMF`), and separate `ALPH` are refused. ICC payloads are not interpreted or color-corrected.

## Correctness fixes in this review

- RFC 9649 allows unused prefix lengths in the stream. libwebp accepts a simple distance tree containing an out-of-alphabet symbol when its other symbol is valid. The staged parser now ignores the unused value; `unused_symbol` fixture decodes to RGBA (10, 20, 30, 255) in Sharp.
- Prefix metadata and canonical code allocation now use fallible reservation and report allocation refusal. Box allocation and other existing paths still need an allocation audit.
- Test fixture lookup uses `&str` as the generic split pattern. The prior implicit crate name is invalid for a dotted/hyphenated staging filename, so the exact test compilation command below sets `--crate-name`. These changes have not been checked by rustc.
- Cancellation now marks the decoder cancelled while retaining its nested owners. The previous immediate drops were unfunded. An explicit controlled close cursor has not been implemented.

## Funded job and bounded-work gaps

Existing image dispatch invokes its children under `RetainedAllocationEffect` with `next_copy_byte_demand`, `next_capacity_byte_demand`, `next_depth_demand`, `RetainedCloneGrant`, returned `RetainedCloneProgress`, and recorded work. The stage instead takes an integer work flag, borrows input rather than owning the binary-source handoff, returns no receipts, has no paid result handoff, and has no `RetireOwned` implementation. Its capacity sum plus conservative headroom is a preliminary rejection policy, not a framework allocation ledger or proof of transient peak admission.

- `retained_bytes` walks every retained prefix tree and group on each transition; this is proportional to group count and is not quoted or charged. Maintain an incremental capacity ledger instead.
- Canonical prefix construction scans up to 2,328 lengths, decoder symbol lookup may scan that alphabet for every one of 15 bits, and metadata/cache initialization writes thousands of elements inside a single transition. They require cursorized work or an honest exact bounded quote and funding.
- Allocating backing storage may be large even when logical initialization is delayed. Quote every distinct capacity before reservation and include transient reallocation, nested frames, immutable source custody, and simultaneous pass input/output. Avoid rescanning retained collections during the quote.
- `ImageFrame::finish`, parser finalization, transform handoff, terminal errors, and Rust drop paths can destroy nested groups or source/output buffers synchronously. A real controlled retirement cursor must own all residual vectors and intermediate frames; use the existing collection retirement and `RetainedCloneGrant.maximum_release_bytes` contract, with paid child cursor birth and terminal handoff. A custom incremental drop shim without those guarantees would not satisfy it.
- Validate VP8X feature flags, ICC semantics, ordering and duplicates against RFC rules and exercise the combinations; the current scanner is conservative and incomplete. Decode ICC/profile custody separately if client semantics require it.
- Validate transformed images across multi-block entropy maps, predictor modes and boundaries, signed color coefficients, all palette widths, maximum group/distance, truncation, corrupt trees and arbitrary inputs. Run Rust tests and fuzz before any integration.

## Exact standalone validation after signed native lane releases

```sh
SEMIO_LANGUAGE=en repo tools exec --light rustup -- run stable rustc --test --edition=2021 --crate-name webp_lossless_stage '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/webp-lossless-stage.local.rs' -o '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated/webp-stage-tests'
SEMIO_LANGUAGE=en repo tools exec --light python -- -c 'import subprocess; subprocess.run([".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated/webp-stage-tests"], check=True)'
```

The first command requires the native tool admission lane. It compiles only the isolated stage and does not check framework integration. On completion, delete the task-owned generated binary using the repository tool runner; preserve the authored fixture, scripts and report.
