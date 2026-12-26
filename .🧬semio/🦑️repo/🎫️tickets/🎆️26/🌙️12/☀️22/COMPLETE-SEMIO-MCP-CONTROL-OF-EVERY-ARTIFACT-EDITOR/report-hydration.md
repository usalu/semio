# 💧️ Report: what the load units of a cold note load are (2026-12-24)

Marking: **[measured]** = gateway-final-trace-2 with the traced note model (`trace2-cold.sh`, log `🗑️generated/editors/trace2-cold.log`, no pauses, sums exact); **[read]** = from the source in `.cache/native-mcp/final-src`, not measured.

## The split [measured]

`completed = settled + fold + hydration_moves + stages + members + replacement records`

| Phase | What one unit is | 0 edits | 1 edit | 7 edits |
| --- | --- | --- | --- | --- |
| Parent history decoder | one item the decoder copies | 120 | 285 | 1,254 |
| Hydration (envelope) | one step that moved a cursor, plus its total | 18 | 30 | 108 |
| Replacement stages | one stage reached | 8 | 8 | 8 |
| Replacement, before the members | one retained-progress item of the initializer (below) | 1,014 | 7,707 | 57,638 |
| Replacement, after | the same, candidate and retirement | 537 | 537 | 537 |
| Members | child artifacts | 0 | 0 | 0 |
| **Sum** | | **1,697** | **8,567** | **59,545** |

- One edit costs 6,870 units, 6,693 of them (97 %) in the replacement before the members. Over 7 edits it is 8,089 per edit on average, so later edits cost more.
- Hydration runs **no replay** for the envelope target: per edit only DecodeForward/Inverse/Metadata/FinishEdit, no PrepareReplay or ReplayCursor. The initializer's fold is the only replay. (An earlier statement of this report, that the history is replayed twice, was wrong and is struck.)
- The 537 after the members is the same for 0, 1 and 7 edits, so it grows neither with the history nor with the note's growing document.
- Store agent, native, target Store (which does replay; demo mutation): 596 / 1,574 / 6,846 units for 0/1/7 edits by replay, 272 / 562 / 2,236 by head (`🗑️generated/editors/store-phases.log`).

## One replacement unit [read]

The status counts the retained-progress items the replacement's own steps pay. The largest step shape in the initializer is the edit digest:

- `ArtifactCanonicalRecordDigest::advance` (`🏪️store/🧵️canonical-edit/🔏️borrowed-digest/🦀️.rs`) encodes the canonical JSON of the edit with `let mut output=[0];`: **one byte per encoder step**, every step paying an item, in up to 64 steps per call.
- The record is encoded **twice**: once to count its length (phase 0), once to hash (phase 3).
- With a 1-byte buffer the encoder's bulk paths never apply (`🧵️canonical-edit/🦀️.rs:390` for byte arrays needs 4; strings and keys copy `min(output.len(), 64)`).
- So a unit is mostly one byte of canonical JSON of forwards, inverse and metadata (and node transitions), times two. A 540-byte stored edit is a few KB of canonical JSON, which is the size of the measured 6,693.
- The multi-operation branch of `NativeEditDigest` and `NativeEffectiveDigest` (`🏪️store/📒️ledger/🔏️digest/🦀️.rs`) pays per 64 bytes and per byte.
- The rest are the per-mutation physical steps of the native fold (`🏪️store/🏗️initialization/🔁️replay/🧬️native/🦀️.rs`: issuer, source, projection, preparation, apply, finish, each one item or more).

**Which part grows with the document [read, unproven]:** the digest follows the size of the edit and of its inverse, not of the document. A growth with the document can only come from the fold's projection and apply steps, or from larger inverses of later edits. The jobs agent counts the initializer natively by phase; that decides it.

**Live documents [read]:** the same `NativeEditDigest` runs for every live edit (`🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🎯️target/🦀️.rs:16-24`, `📒️ledger/🏁️publication/📚️metadata/🦀️.rs:87`). That is a cost per edit in every editor, constant in the history length; the growth of `prepare` with the history (6.7 s at edit 20, 13.5 s at edit 120) is not explained by it.

## The fixed 1,551 at 0 edits [measured number, read meaning]

1,014 before the members and 537 after: envelope validation, owner and catalog admission, genesis binding, candidate build and retirement. 537 is constant (above). Whether the 1,014 grows with a larger genesis document is not measured: the three cuts share one genesis.

## Corrections

| # | Where | Change | Gain |
| --- | --- | --- | --- |
| 1 | `🧵️canonical-edit/🔏️borrowed-digest/🦀️.rs`, `let mut output=[0];` | a 64-byte buffer (same digest) | strings and keys up to 64 bytes per step, byte arrays up to the buffer; on the digest share a factor of several [estimate]; loads and every live edit |
| 2 | same file, phases 0 and 3 | take the length from the first pass of the hash, or frame the length after the bytes | factor 2 on the digest share, changes the digest format, so only together with a format version |
| 3 | status counter (`🗄️document-archive-load/🦀️.rs:334`) | report the terms separately | no gain in cost; the next measurement needs no special build |

Not done here: no code in those files (jobs and store agents own them).
