# Green republish after a contract edit (g1-m10-324)

## Gap

A worker adopts the newest verified green receipt under `v1/fleet/green/<triple>/` whose five contract digests equal its checkout (`greenSelectV1`). Every edit of a contract file made all receipts incompatible until some host happened to compile and publish; only install flights did that. A worker whose tree could not be promoted (source `adopt`) was refused with "no green generation could be adopted".

## Fix: the heal watcher (`🚦️ready/🩹️green-heal`)

Module with schema (`🧬️schema/🔣️.json`: policy, texts EN+DE, record shapes), logic (`🟦️.ts`), real ports (`🔌️real/🟦️.ts`), Python oracle (`🐍️.py`), vectors (`🧪️vectors.json`), tests (`🧪️tests/🟦️.ts`). It runs inside the readiness role (`runReady`, worker branch, `heal.tick()` on the existing periodic timer, skipped while the host warden sheds load, `heal.stop()` in the role's `finally`; `SEMIO_GREEN_HEAL=off` disables it). Because it lives in the role's closure, a code change restarts it like the rest of the role.

1. Observe (every `tickMilliseconds`, 30 s): `createGreenHealObserverV1` compares `greenContractsV1(root)` with the verified receipts via `greenSelectV1`; signatures are verified once per receipt set. No fleet class, store or contracts means nothing to do.
2. Debounce: wait until the contract set and the replicated tree (`ports.tree()` stamp) were quiet for 120 s, never longer than 30 min per need (`greenHealSettleV1`, same shape as the stage `readySettleV1`). A contract edit during the wait restarts the window.
3. Eligibility: host is ready without a failure, no stage in flight, repo binary present, not shedding, and the live tree is promotable (`greenHealPromotableV1`: no sealed refusal marker that still describes the live tree for the door and the install kernel).
4. Election, no coordinator: each host waits `rank * 120 s`, where `rank = sha256(set + origin)` (first 32 bits, deterministic), then claims the contract set in the fleet store by creating `v1/fleet/green-heal/<triple>/<set>/claim-<n>.json` (hard link of a temporary file: atomic, exactly one winner per number, never half visible; verified with 8 racing processes). The holder renews `beat-<n>.json` every 30 s; a claim without a beat for 180 s is abandoned and `n+1` is claimable at once. Others say "built by <origin>" and wait.
5. Build: the holder runs the stage command of `repo-mcp` (`repo run repo-mcp:install`) with `SEMIO_REPO_INSTALL_SOURCE=heal` (adopts a compatible generation that appeared meanwhile, else compiles and the install script publishes the receipt). Output streams to `.cache/f/green-heal/install.log`, progress is said every 60 s (both languages) and written to `v1/origins/<origin>/green-heal.json`.
6. Bounds and cancellation: 90 min time bound, whole process tree stopped gracefully (`terminateOwnedProcessTreeGracefullyV1`) on timeout, role stop, a moved contract set, or a compatible receipt that stays for 60 s. A cancellation writes `outcome-<n>` state `cancelled`, costs no attempt and files nothing.
7. Failure: `outcome-<n>` state `failed` with cause and log tail, and an automatic fleet blocker through the blockers domain (`new Blockers(root, origin).report`, same as `repo blocker report`): category build, severity blocking, area "green republish", summary from the normalized cause (the same fault on two hosts is one blocker), bilingual suggestion, evidence = outcome file and status. Next attempt after 10 min, 20 min, ... (cap 60 min); after 3 failures the set is left to the next contract edit (a new set has a fresh budget). A published outcome that left the set incompatible counts as a failure.

## Tests

`🩹️green-heal/🧪️tests/🟦️.ts`, 13 pass: TS == vectors == Python for set digest, rank, back-off, settle, record view, decision (42 vector rows); claim race across 8 processes; election among 5 hosts (exactly one build, the lowest rank, others idle); ineligible host and takeover of a silent holder; debounce (edits every 15 s delay, max wait bound, contract edit restarts the window); failure (one blocker with cause, back-off, exhaustion, new set resets); cancel (role stop, moved contracts, appearing receipt); real child process (stream, exit code, timeout, tree stop on cancel, missing binary). Real observer against the real store here: `fleet: true, compatible: true`, set `c1657d4a...`, promotable.

## Sealed trampoline test file (`🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts`)

Cause: the fixture drifted, not the refusal logic. Since 2026-12-17 the capture holds a file that does not parse at its last proven bytes (`nxAuthorizerCapturedHeldV1`, `🩹️torn-import`, `lastProvenFallbackV1`), so fixture tree `S` (`export const v=;`) with an existing snapshot is promoted ("refreshed") instead of blocked. Two consequences:

- Code: when the held-back candidate equals the current snapshot (or a stored receipt), `resolveSealedImplementationV1` skipped the `heldBack` notice entirely, so a user never learned a broken edit was not live. The notice and the diagnostic rows (`tool/helper.ts:1:16 Unexpected ;`) are now emitted in that case too (`📤️promotion/🟦️.ts`).
- Test: the held contract is asserted with `S` (exit 0, "held back at their last proven bytes", EN and DE, row `1:16`), and every case that needs a refused tree (promote exit 1, blocked marker, far too old, repo:install exit 75) now uses fixture `X` (parses, throws on load: `tool/helper.ts:2:7 error: X`); a cold store with `S` still ends with exit 75.

Result: 17 of 22 pass (was 10). Not touched, not caused by this work (failing before and after): `background-promotion` notice missing in three tests (stale light command, settle window, background cache gc), pinned partition group `No coherent authenticated partition group` (pins test, cold named fleet run). Other failures seen in neighbours while running: `🧪️tests/🛟️last-proven` (6 vector failures in unchanged `lastProvenFallbackV1`), ready test "retry exit 75 waits the first back-off" (120000 vs 30000).

## Open

- Workers whose `repo-mcp` stage runs with source `green` still compile themselves when no receipt fits and the tree is promotable; the watcher mainly removes the compile storm and the `adoptRefused` failures. Making that stage wait for a claimed heal instead of compiling is the next step.
- Rust twin not needed (watcher is TS only); no Rust or Go oracle exists for the ready role.
