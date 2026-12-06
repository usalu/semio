ready to land: /Users/ueli/semio-wave-sp/1204/FR2/stage

# FR2 (12/05 00:20): "this machine is not Ready (Incomplete fleet observation)"

## Finding (Q1)
- Source of the string: `🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts`, `workers()`. Both throws ("Incomplete fleet observation / Unvollständige Flottenbeobachtung") fire when the native child `<repo> --read-fleet workers <store> <now> --origin-only <origin>` ends without a complete answer.
- The reader binary was GUESSED: `readyRepoBinaryV1(homedir())` takes the first `repo` in `~/.local/bin`, then the launcher dir. On this machine neither can read: `~/.local/bin/repo` (Nov 15) answers `unknown flag: --read-fleet`; the launcher answers `needs the full native command, this is the launcher only`. Proven by running both read-only. The exit code and message are dropped (stderr ignored, `complete=false`), so every cause reads as "Incomplete".
- `repo fleet status` on the same store at the same minute shows 16 Ready workers: the data was there; only the guessed reader could not read it. Its own readers use the filesystem reader when no bound native reader is set; the checkout-test replica had no such path.
- Two places show it:
  - Worker side: `ready()` reads the worker's OWN row, fails, and the worker refuses with `refusal.not-ready` = "this machine is not Ready (Incomplete ...)". This is the B174648 typecheck/tests lines and B193013; the machine named in front of the colon is the refusing peer (g1-m13 etc.), not the asker.
  - Asker side: `peers()` throws the bare "Incomplete" and the gate counts it as `infrastructure` (B214845: "infrastructure: Incomplete fleet observation", Rust gate groups, suite-law, tests).
- Does the asker's own readiness block offload? No. The client and the gate never call `ready()`; only the worker does (`👷️worker`, line 56), correctly, because the worker executes. The asker was blocked because it could not observe any peer. Pinned in a test: an asker that is itself not Ready, has no record, or is the group server still sees the Ready peers.
- How often/how long: `Incomplete fleet observation` in 3 of the H403 land logs (B174648 x2, B193013 x2, B214845 x5; every gate that tried the fleet). Fleet counters: `infrastructure` declines 72 in 15 min, 87 in 60 min, 1830 in 24 h, all on g1-m01 (the asker); 2236 of the declines total. Permanent for as long as the account's `repo` binary lacks the reader flag, not a transient stall. Not the CAS clamp and not FO1's endpoint stalls.

## Fix (staged, 4 files, 2 new)
- `replica/🟦️.ts`: the readiness records are read from the fleet store itself (`collectReadyWorkersV1` without executable, the reference reader the native one is tested against). `reader` (launcher-bound, `SEMIO_FLEET_NATIVE_READER == SEMIO_TOOL_REPO`) is the only other source; the path guess `readyRepoBinaryV1(homedir())` is gone. A named origin without a record gives `[]` / "no readiness record" instead of an exception. No fallback chain: one source per call.
- Incomplete observations name part, source and cause via `checkoutReplicaIncompleteV1` (schema `replica/🧬️schema/🔣️.json`, en and de): e.g. "Incomplete fleet observation: the readiness record of g1-m13 could not be read from the fleet reader /x/repo (it ended without a complete answer) / Unvollständige Flottenbeobachtung: die Bereitschaftsdaten von g1-m13 konnten nicht aus dem Flottenleser /x/repo gelesen werden (er endete ohne vollständige Antwort)". Causes: store holds no worker record, reader ended without a complete answer.
- Wiring (no new call site needed, all use `fleetCheckoutReplicaV1(root)`): gate idle probe `🔬️test-file/🌐️remote/🟦️.ts`, `🔌️client/🟦️.ts` (`peers`, `cut`), worker `detectWorkerCheckoutTestsV1` (`ready`). The remote-operation client keeps passing its launcher-bound reader.
- Not touched: WC1's `placementStandingV1` files and the shared checkout-test schema, FR1c files (no overlap; the precheck says OK).

## Proof
- One overlay at nice 15 (`BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`), deleted afterwards.
- New test `replica/🧪️tests/🟦️.ts` (6 tests, 30 expects) with the independent Python oracle `🐍️.py` (reads the raw `ready.json` files, shares no code): Ready peers per platform, own readiness, named peers, asker not Ready/without record/server, the real `checkoutTestGateV1` dispatch (offload with peers, `no-idle-machine` with none), the bilingual messages for empty store and failing reader.
- Before (live replica code, same tests): 4 of 4 runnable tests fail with the incident string `Incomplete fleet observation / Unvollständige Flottenbeobachtung` on this machine. After: 6 pass, 0 fail.
- Neighbour `checkout-test/🧪️tests/🟦️.ts`: 23 pass, 1 skip, 12 fail, byte-identical failure set before and after (fake `/checkout` root and scheduler cases failing in the overlay environment, not mine). `test-file/🧪️tests/🌐️remote`: 24 pass.
- Stage-restricted `landTypecheckV1` (10 files, 8 importers): 0 errors in stage files; 2 remain in `checkout-test/🧪️tests/🌐️scheduler/🟦️.ts` lines 78/79 (same as FO1 found, untouched).

## Queue and leftovers
- `FR2 /Users/ueli/semio-wave-sp/1204/FR2/stage` after WC1, no `after`. Precheck prints OK for FR2 (rest of the queue unchanged).
- The bound-reader path is still fragile where `SEMIO_TOOL_REPO` is a binary without `--read-fleet` (this machine's `~/.local/bin/repo` is such a binary): remote-operation calls would report the new named "reader ended without a complete answer". `repo run repo-mcp:install` on those accounts fixes it; stderr of the reader is still dropped by `observeProcessLinesV1`, so the exact flag error cannot be shown yet.
