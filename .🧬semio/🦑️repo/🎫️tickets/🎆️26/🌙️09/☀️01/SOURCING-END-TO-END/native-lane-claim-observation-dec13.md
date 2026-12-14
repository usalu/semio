# Native lane claim observation — 2026-12-13

The native lane `stale` predicate had a second heartbeat-age branch that marked a valid holder stale whenever process birth could not be read, even when the existing identity API could not positively establish that the PID was absent. That bypassed the conservative `holder_alive` decision and could make `claim_held`, pool census and claim replacement treat an unknown holder as dead.

The live source now evaluates one sampled birth and removes this contradictory branch. Matching birth within the existing 3,000 ms tolerance stays live; a different observed birth or confirmed absence becomes stale after the existing 1,000 ms grace; unknown birth with no confirmed absence stays live regardless of heartbeat age. The process identity API currently reports `None` for both unavailable birth and a zombie, so an otherwise unconfirmed zombie remains conservatively protected. Malformed-marker age handling is unchanged.

Six shared JSON cases cover matching, tolerance, mismatched birth, inaccessible identity, confirmed absence and grace. Independent SQLite evaluated all six successfully; the mounted Rust law consumes those vectors, but has not been compiled or run. Scoped `repo limits` passed (four files, one manifest and one compile unit). The installed native generation `d4343e5f7fd8` predates the fix: no live service, installed binary or collector was restarted or claimed fixed.

The separate encoder attempt settled exit 75 on its ordinary 8 GiB Cargo storage gate, before any Cargo child or compiled unit. Its capture and output are in `🗑️generated/encoder-qualification-dec13`.
