# Two-phase reservation of tooling freshness checks and promotions (2026-12-17)

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` unless noted.

## Problem
`withSealedPromotionCapacityV1` reserved the learned publication size (flat 5120 MB, taught up to 8192) before the freshness check of every foreground start. Checks that promote nothing hold under 100 MB, so 4-5 concurrent `repo` commands queued 5120 MB waiters on the 32 GB coordinator.

## Existing primitives (checked first, nothing new invented)
- Quiet grants: `withHostCapacityV1({request: quiet, upgrade: full})` admits a small row (`quietHostRequestV1`) under the id of the full request; the holder grows it in the fair queue when any process calls `upgradeBuildCapacityV1` / `requestHostCapacityUpgradeV1` or its tree outgrows the row (`outgrown`), and `learn(run)` reports `executed`.
- `declareHostCapacityNeedV1` (already used by the inherited branch of the capacity wrapper).
- `hostOutgrownFixedMegabytesV1` + `recordHostOutcomeV1` for the learned-peak semantics (unchanged, Rust mirror untouched).
- Gap: `reserveRootCommandCapacityV1` could not pass `upgrade`/`learn`; it now can.

## Design
1. Phase 1 (check): standalone start is admitted quiet at `check` MB = max(`promotion.verify.checkMegabytes` 256, largest stored peak of class `command:tooling-check` + margin), capped by min(publication size, `estimates.quietMaximumMegabytes` 1024). The full request (publication size, retained, learned as before from `command:tooling-publication`) is the `upgrade`.
2. Phase 2 (due): `resolveSealedImplementationV1` calls the new `due` hook under the entry lock, after the fresh / known-blocked / served-by-peer exits and before the first capture. The hook (memoised, shared by the parallel entries of one start) declares the need, calls `upgradeBuildCapacityV1` (fair queue, progress lines, cancellable) and returns when the grown reservation is held. A start that is served by a peer or finds the tree fresh never upgrades; waiters on one entry lock hold only the small row.
3. Explicit promotion (`SEMIO_REPO_SEAL=promote`) and non-phased callers reserve the publication size up front (`phased` absent), `due` is a no-op. The inherited-grant branch is unchanged.
4. Learning, two separate classes: the memory guard (darwin footprint) or, without a guard, the gate's `learn(run)` stores the peak under `command:tooling-publication` when the run was upgraded (or outgrew and was stopped) and under `command:tooling-check` otherwise. Existing stopped-run lower-bound teaching is kept. Only `ok` or executed runs teach.
5. Refusal: `upgradeBuildCapacityV1` answering `absent` (grant gone) fails the promotion with a bilingual error; the memory guard keeps reading the live grant, so its threshold follows the grown reservation.

## Files changed
- `🏛️sealed/🔣️.json`, `🏛️sealed/🧬️schema/🔣️.json`, `🏛️sealed/🟦️.ts`: `promotion.verify.checkMegabytes` (256).
- `🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts`: phases, `due`, check class, `taughtCheckMegabytesV1`, `recordPeakV1`, ports `phased`/`check`, guard learn callback.
- `🏛️sealed/📤️promotion/🟦️.ts`: `SealedDepsV1.due`, called before `step("capture")`.
- `🏛️sealed/🔁️promoter/🟦️.ts`: option `due` passed through.
- `🏛️sealed/🚦️trampoline/🟦️.ts`: `TrampolineDemandV1.due`, `work(admitted, signal, due)`, `promoteGroup` passes `{phased:true}`; the explicit promote mode does not.
- `🌡️host-capacity/🟦️.ts`: `reserveRootCommandCapacityV1` gains `quietMegabytes` and `learn`.
- Tests (new): `🏛️sealed/🔁️promoter/🎟️capacity/🧪️tests/phased.test.ts` + `phased.json` (language-agnostic cases), `🏛️sealed/📤️promotion/🧪️tests/due.test.ts`, `🌡️host-capacity/🧪️tests/🚪️root-command/phased.test.ts` (real gate: quiet admission, growth waits in the fair queue behind a 12 GB holder, grows after release, learner sees `executed`), one test appended to `🏛️sealed/🚦️trampoline/🧪️tests/foreground-capacity.test.ts`.

## Verification
- bun 1.4.2 (pinned runtime): capacity suite 16 pass (phased 5, memory 4, contract 7), promotion `due`+cancellation 3 pass, host-capacity phased 2 pass (3 consecutive runs stable), trampoline `foreground-capacity` 11 pass.
- Wider run of trampoline, promoter and promotion folders: 6 failures and 4 load errors, all from other lanes' in-flight work (tests import exports that do not exist at HEAD: `trampolineKernelEntriesV1`, `inheritedPartitionRefusalV1`, `failedOwnedDoorStartV1`, `automaticReinstallV1`, `sealedCaptureOptionsV1`, `nxAuthorizerCapturedStructureV1`; plus one 5 s timeout in the pin-store test). None touches the changed code.
- Live (g1-server, grants read from `~/Library/Caches/semio/host-capacity`): right after the change replicated, 5 concurrent `tooling freshness check` requests appeared as 796 MB waiters (need 796, not 5120; the size is learned from the machine's stored check peaks), queued 36 s only because two 5120 MB holders were present: pid 37434 (a genuine promotion of my edits, label `tooling freshness check`, upgraded to 5120 and observed up to 2.9 GB) and pid 18887 (`tooling publication`, started on the old code, 5120 reserved, 361 MB observed for 11+ min). The queue then drained. Four further concurrent `repo capacity status` runs created no grant and no waiter.
- Typecheck: `repo typecheck --local` of the six source files was started; see the end of this file.

## Caveats
- A start whose tree drifted by stat but not by content (no-op refresh, about 1.1 GB) still upgrades to the publication size, but only the lock holder per entry does; peers hold the small row. A third intermediate class would remove that; not done.
- Small checks still queue (reason `memory`) while old-code 5120 holders exist; this clears as old processes end. `repo capacity status` through the CLI hit "report budget reached" during the load; the MCP `capacity_status` worked once (185 KB JSON).
- The trampoline tests that run real capacity teach the real machine store (existing behaviour), which is why the check size was 796 MB rather than 256 on this machine.
- Ticket was not opened or closed by me (folder given by the caller).

## Typecheck result and live observation
`repo typecheck --local` of the six files did not reach the compiler: its start found a due promotion, held the quiet 1024 MB row, then logged `waiting ... to grow the reservation from 1024 MB to 5120 MB` behind two 5120 MB holders (`tooling freshness check` of another run, and `tooling publication` of the old code) and was grown after 195 s, promoted (1 file held back for an unrelated schema error in `📁️filesystem/🧾️observation/🔁️churn/🔒️sealed/🟦️.ts`, another lane), and the run ended with exit 130 at my 280 s timeout. This is the two-phase path working live (quiet row, upgrade in the fair queue, promotion), but the type check itself is unverified; bun ran all new and touched tests green. Re-run `repo typecheck --local <files>` once the old 5120 MB holders have ended.
