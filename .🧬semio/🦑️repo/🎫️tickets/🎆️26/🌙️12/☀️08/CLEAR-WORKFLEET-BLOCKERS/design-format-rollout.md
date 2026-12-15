# Reader-first rollout of a grant format (flight 88, MEM)

## What went wrong
`Protocol.grantFormat` is read from the checked-out schema by every process that runs live-tree code (the relay, warden, scheduler, a test). The binary installed on the host reads only the format it was built with. The fold raised the number in the working tree first, so running processes wrote format 10 into the machine ledger before any binary could read it, and every `repo cargo` refused.

## Rule
The format a process WRITES is never the format of its own source; it is the highest format the installed reader on this host is known to read, and never more than its own. Source may carry format N+1 code long before it writes N+1.

1. `Protocol.grantFormat` stays the highest format the source can READ and WRITE (N+1 after the fold).
2. New schema field `Protocol.grantWriteFormat` is not stored; it is computed: `writeFormat = min(Protocol.grantFormat, installedReaderFormat(host))`.
3. `installedReaderFormat` is a probe of the installed binary's sealed manifest (the same file the change-sets switch reads), which carries the `grantFormat` the binary was built with. No manifest, unreadable manifest, or a manifest without the field means the oldest supported format (never the source's).
4. A writer that must write a shape older than its own source (N while the source is N+1) writes the N shape: the fold keeps a `downgrade(row)` pure function (N+1 row to N row plus sidecars), which is exactly the split of the ladder sidecar; the vectors cover both directions.
5. Order of a rollout: (a) land source that reads N+1 and can write N (flight k); (b) install the binary built from it on this host (its manifest now says N+1); (c) from then on, probes on every machine raise the write format by themselves. No flight needs to "switch on" N+1 and none can break an older reader that has not been installed.
6. The ledger refusal of an unknown newer format stays (it protects a reader from a row it cannot parse); it is not the rollout mechanism.

## Tests (test-first, language-agnostic vectors plus a third-party check)
- Vectors `🧪️tests/🚦️format-rollout/🔣️.json`: manifest says 9 / 10 / absent / garbage, source 10: write format 9 / 10 / 9 / 9; the written row validates against the Grant of that format (JSON Schema validator as the third-party oracle).
- Twins: the pure function `hostGrantWriteFormatV1(sourceFormat, manifest)` in TS and Rust read the same vectors.
- Integration: a gate with a fake manifest at 9 never leaves a `.format` of 10 in its directory.
- Hermetic ledger (done, see below): tests can never reach the machine ledger, so no test can run this experiment on the real one.

## Hermetic ledger
`🧹️scratch/📜️script.ts` (test preload of the root `bunfig.toml`) sets `SEMIO_HOST_CAPACITY_DIRECTORY` to a private directory in the test scratch, test `🏠️hermetic-ledger`. Limits: bun started from a subdirectory does not read the root `bunfig.toml`; only `bun test` from the repo root (what `repo test-file` does) is hermetic. Live-tree processes that are not tests (relay, warden) legitimately use the machine ledger; the probe above is what protects them.
