# Absent package memo and the framework-actor/page drift loop (2026-12-15)

## Findings

1. The memo is not the cause. `packagesHoldV1` (authorizers/🟦️.ts, called by `replayCapturedV1` and `replayCapturedPartialV1`) re-resolves every recorded `package` observation; a row recorded `candidate:null` that now resolves returns false, so replay is not served and the capture re-resolves. The memo files for every entry under `~/Library/Caches/semio-repo/source-memo` hold no `framework-actor@absent` mark, and fresh captures (probe with/without memo, read session, `workspaceSources`) record `@semio-tech/framework-actor/page` as resolved. New test pins this (absent -> installed, installed -> absent, version move, absent stays absent).
2. The stale `@absent` lives in the sealed snapshot `d99198b8...` of the door entry (`🏛️sealed/🚪️entry`, written 16:05 CET during the node_modules reinstall; `checked.json` says `drifted:true`). The front door serves it ("drifted-served") whenever a fresh promotion is blocked; the loader drift guard then refuses and exit 75 follows; the trampoline withdraws the pointer, the next start promotes again.
3. Promotion is blocked, deterministically (not a transient), by a peer's in-flight move: capturing the door entry throws `ENOENT lstat .../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧹️disk-watermark` (`directoryIdentityV1`, authorizers 🟦️.ts:140). `🛡️warden/⌨️main/🟦️.ts` (lines 24-25) dynamically imports `../../../../../../🛍️products/🦑️repo/.../host-capacity/🧹️disk-watermark/...`, and the directory exists only under `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark`, so the data-directory discovery of the warden schema neighbours fails. Probe: capture of entry `🚪️entry/🟦️.ts` throws this; capture of `🏃️task/🟦️.ts` (4094 files) succeeds and is clean.
4. The `@absent` of the page package at 16:05 came from a capture during the reinstall (resolution threw, non-eager importer, so it is tolerated and recorded as absent), as the coordinator's importer edits side-stepped.

## Fix

- Test added: `🧪️tests/🧊️memo/🟦️.ts` "the source memo proves every remembered package resolution..." (table of cases `before`/`after`).
- To unblock the release: make the door capture succeed (the `disk-watermark` path the warden imports must exist where it is imported, i.e. finish or revert the host-capacity move), then a promotion replaces the stale snapshot.

## Probes (ticket generated folder)

`🗑️generated/absent-memo/probe*.ts`, run with the pinned bun directly (not through the sealed door).
