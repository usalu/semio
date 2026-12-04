# A grant outlived the work it funded (`repo run`, pid 74501, 5382 MB reserved, 284 MB observed, 5 h)

## Root cause

Two independent faults added up.

1. The parent never finished. `runOwnedNxInvocationV1` -> `NxScript` (`⚡️caching/🚀️bootstrap/📜️script.ts`) spawns Nx with `stdio: ["inherit","pipe","pipe"]` (monitored runs) and settles its status on the child event `close`. Node emits `close` only after the process has exited AND every pipe has ended. Any process Nx started that outlived it (a detached task, a daemon, a half-killed task tree: 95483, 95408 and 94371 were SIGTERMed by hand) inherits those pipes, so `close` never comes, `await status` never settles, the run stays in its `execution` phase and its capacity grant is never given back. Nothing bounded the wait between `exit` and `close`. The earlier 3 h hang in `🔎️note-build-silent-wait.md` had a different trigger (a throwing `close` handler) but the same shape: an await that no event can resolve. Pid 74501 was gone when I looked, so this is derived from the code and the incident, not from a sample of the live process.
2. The broker kept charging the idle grant. A grant of the operation `run` whose tree holds 284 MB of 5382 MB is charged by the ledger as: while ramping (`rampMilliseconds` of a long class), `keptHostMegabytesV1`, whose settled branch keeps `max(rampIdleKeepMegabytes 3072, 1.5 x observed)`, so about 3 GB stayed counted as unrealized memory for hours. That is exactly the 3-5 GB a project graph slice needs, so the slice sat in "waits ... then runs alone". There was no rule that notices a grant whose work is gone.

## Changes

### 1. Bounded wait for output pipes (typed failure, grant released)
- New `🏗️build/🔧️tools/🧶️nx/🧷️pipe-linger/🟦️.ts` with `🧬️schema/🔣️.json` (`graceMilliseconds` 15000, English and German line): `closeLingeringNxPipesV1(child)`. After `exit`, if `close` has not arrived within the grace, the pipes are destroyed, `close` arrives with the real exit status/signal, and one bilingual line says why. Nothing happens when `close` arrives in time.
- `⚡️caching/🚀️bootstrap/📜️script.ts`: called once in `launch()` for every Nx child, so all the `close` consumers (status, retries, spooling drains) benefit. A killed task now ends the run through the existing `nxCloseCodeV1` -> `nx.run-failed`/`nx.run-stalled` refusal, and `withHostCapacityV1` cleans the grant up.

### 2. Broker safety net (`memory.idle`)
- Policy (schema first, `🧬️schema/🔣️.json` `Policy.memory.idle`, shipped values in `🏗️build/🔣️policy.json`): `afterMilliseconds` 600000, `childlessAfterMilliseconds` 120000, `observedBasisPoints` 1500, `keepMegabytes` 512, `keepBasisPoints` 20000.
- Pure rule `idleHostMegabytesV1` (`📏️decision/🟦️.ts`): a grant whose tree held under 15 % of its reservation without interruption for 10 min (2 min when its process also has no live child and nothing attached: no job, no compiler) is charged `max(512 MB, 2 x observed)`, never more than reserved. Wired into `keptHostMegabytesV1` (ramping/settled charge) and `chargedHostMegabytesV1` (retained charge: decision, hold-and-wait and warden all read it, so no reader disagrees). Never idle: graph plans, farm children (`holder`, `graph-farm`), quiet, lent, rebuild-phase grants, grants without the clocks (older holders, never observed).
- Regrowth is safe: the holder measures the two clocks at every heartbeat (`lowSinceMs`, `childlessSinceMs`, new fields of the `GrantStats` sidecar, so the grant row and `Protocol.grantFormat` do not change). The heartbeat that sees the tree reach 15 % again drops the clock and the grant is charged as before, in full for a grant that was idle only between phases; the existing elastic regrow path still applies. A new child ends only the childless clock.
- Gate (`🎫️gate/🟦️.ts`): `idleClocks` in the heartbeat (the child table is read only while the grant is low).

### 3. Reporting
- `repo capacity status`: lines `idle` / `orphaned` (new messages `grantIdle`, `grantOrphaned`, English and German) with pid, idle seconds, reserved, observed, charged and age; `--json` has `idleGrants`. Function `idleHostGrantReportV1`.
- `repo doctor`: new rule `capacity.grant-orphaned` (warn, with pid, idle seconds, age and the charged megabytes, even when nobody waits); the existing `capacity.grant-idle` (needs a waiter) is unchanged.

## Tests
- `🌡️host-capacity/🧪️tests/💤️idle-grant/`: `🔣️.json` (language-agnostic: 17 charge cases, the shipped policy, and the admission case "a 5 GB grant at 284 MB observed with no children for 30 min must not block a 4 GB request" plus four contrasts: no policy, no clocks from an older holder, regrown to 2000 MB, low for only 2 min), `🐍️oracle/🐍️.py` (independent implementation), `🟦️.ts` (5 tests, including the heartbeat writing and clearing the clocks and the bilingual status lines): 5 pass.
- `🧷️pipe-linger/🧪️tests/🟦️.ts`: a real process exits while a grandchild holds the pipe: `close` after the grace with exit status 7 and the bilingual line; an ordinary process says nothing; 3 pass.
- Doctor: new fixture case plus the oracle line in `🩺️doctor/🧪️tests/🐍️.py`; the doctor suite passes (the one failing probes test, the remote-cache retention record, is unrelated).
- Already failing before this change and untouched: `🔐️ledger-update.test.ts` (second language), `🧾️grant-record` (format 2 vs 1), `🎚️elastic-reservation` (790 vs 786 MB), warden compressed cases, farm/unit-growth/phases (sidecar and watermark line counts), tests that need `SEMIO_TEST_PYTHON_BINARY`. I confirmed by a copy of the policy without `idle` that `ledger-update` fails the same way.

## Not done
- No live sample of the stuck run exists (pid 74501 had ended), so the `close` wait is the best explanation by code, not a proven one. If it recurs, `sample` the parent: a parked event loop with the Nx child already gone confirms it.
- `repo doctor` does not offer a fix that stops an orphaned holder (it asks the owner).
