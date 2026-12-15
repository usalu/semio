# Persisted lineage (lane ATM)

## Problem
`lineageRelationV1` (TS) and `lineage_relation` (Rust) decide `ahead`, `behind` or `unrelated` from a chain of content hashes per path. Today the chain lives in memory (Rust `Lineage::chain`) or in a 1000-path memo (TS `histories`). After a restart or snapshot jump an unrecorded base is reported `behind`, so the stale-writer check cannot tell a stale copy from an unrelated edit.

## Design
- The chain is derived, never stored as truth. Source: the journal puts of the path (`base` field links a put to the content it replaced) plus the manifest head.
- Persisted form: an event-sourced `lineage-checkpoint` memo per path group (hash chain, newest first, capped at `chainDepth` = 64), written with the state save, rebuilt from the journal when absent or when its head differs from the manifest head.
- Snapshot: the snapshot row of a path carries `chain` (up to 16 hashes). A replica that jumps via snapshot seeds its chain from it, so `base` of a later put is found.
- Relation rule (unchanged vector semantics): base in chain after head position gives `ahead`; base equal to head gives `equal`; base absent from a complete chain gives `unrelated`; base absent from an incomplete chain (checkpoint capped or missing) gives `behind` until the journal walk completes.
- Deviation 3 revisited once Rust persists: `unrecorded` returns `unrelated` only for chains marked complete, else `behind`.

## Twins
- Rust: `journal/lineage` gains `Lineage::seed(path, chain, complete)` and `Lineage::dump`; engine state save writes the checkpoint through the existing state memo. Closure crate, so draft only until flight 86 lands.
- TS: `histories` memo gains `complete` and the snapshot `chain` seed in `restoreHistory`; the relation reader treats an incomplete chain as `behind`. `🟦️.ts` of the replica is outside the closure but is edited only after the Rust side so the vectors stay shared.

## Vectors
Add `lineageCases` rows: complete chain unrelated base, incomplete chain unrecorded base, snapshot-seeded chain. Python oracle gets the same three rows first.

## Status
Design only. Rust part waits for LANDED; TS part follows the Rust vectors.
