# 🔴️ Gate 41 joined: the four red cases of the mesh main test

Source: `FAST-LANDINGS-AND-TESTS/🗑️generated/mesh-mesh-41-CHECK-ONLY-stage.log` (55 pass, 4 fail, 519.8 s). Nothing of the mesh main test, `🚨️emergency` or `🧹️build-outputs` was started; no worker was called; nothing landed. `join-gate-41.py` was changed by additions only and **not run**.

## 1. "an adopted seal …": the gate-restore of entry-guard-stage

- Cause: `ENOENT … copyfile …/🥾️entry/🩹️gate-restore/🟨️.mjs` (test line 384). Live's case differs from 41's in exactly that one added `mkdirSync`/`copyFileSync` pair. Live has no such file; `entry-guard-stage` brings it (all its bases equal live), and `mesh-41-stage` lists that stage in `after`.
- Read, not run: entry-guard's `boot.mjs` imports `./🩹️gate-restore`, `./💽️statfs`, `./🧩️gate-closure`; the case copies all three. `gate-restore` imports nothing relative. `stageNativeV1` is called directly, so the new start guard of `main` is not passed.
- Not confirmed by a run: the case stopped at the copy, so none of its assertions has been reached on this text.
- Change (added): the CHECK form gets that one file as a fixture while live lacks it; the joined stage does not. The CHECK form still runs live's boot program, not 59.

## 2. "restart-replica loads the replica agent again …": the guard has a port, the test did not use it

- Cause: `Refused under a test runner: launchctl enable gui/501/tech.semio.fleet.replica … pass the port run`.
- `meshRegisterReplicaV1(platform, home)` takes no `run` port, and the macOS path of `meshRestartReplicaV1` uses the module's `run` even when `ports.run` is given (it serves Linux and Windows). What the guard offers is `meshPermitV1(permit, body)` (`⚔️commands`), already used by the sshd case and `⚔️commands.test.ts`.
- Change (added): the body runs under `meshPermitV1`; the permit lets through only `launchctl enable|bootstrap`, and only while the invented folder is first in `PATH`. `kickstart` stays refused. No change to the guard. The kernel guard still denies `/bin/launchctl`.
- Seen on the way, not changed: the `meshRestartReplicaV1` part reads the real home, so it needs a machine that has the replica plist. The hub has it (inferred from live being green).

## 3. "end to end over a real sshd …": switched on by 41 on purpose; cannot pass under the kernel guard

- Not lost in the join. Live line 143 is `test.skip(`; `mesh-41-stage` line 144 is `test(` with its own ports (`ListenAddress 127.0.0.1`, `meshPermitV1(own, …)`), from `mesh-test-guard-stage` (`mesh-41.md`: the three skipped cases "come back with ports of their own … None has been run").
- Cause (mechanism measured, sshd itself not run): the CHECK form carries `kernel-guard-stage`, which confines the test process with a Seatbelt profile that children inherit. macOS sshd sandboxes its pre-login child itself (`/usr/libexec/sshd-auth` contains `ssh_sandbox_init`, `sandbox_init: %s`). Measured here with `sandbox-exec`: under the guard's kind of profile a second, restrictive profile is refused (`sandbox_apply: Operation not permitted`, exit 71), alone it applies (exit 0). A refused child ends the connection: `ssh` 255, 20 times.
- The guard's policy exempts test files that sandbox themselves (`kernel.sandboxed`); the mesh main test is not one (its `exceptions` row has no `environment`, so it is confined).
- Allowed to run here? `banned-tests.md` gives the mesh main test on the hub "the same" as the row above: "free through `repo stage test`, the skipped case stays skipped". 41 un-skips it, so as written it is not covered. Also: the forced command under sshd does not get `NODE_ENV`, so the command guard does not hold inside that gate; without the kernel guard it would act on the real machine (the verbs used only read, plus `resume` of the case's own two processes).
- Change (added): `test.skipIf(process.env["SEMIO_REAL_SSHD_TESTS"]!=="1")`, a visible skip; 41's ports stay in the case.
- Open, for the main session: the case then runs nowhere by default. To run it on macOS it must move into a test file of its own that is listed in `kernel.sandboxed` (its gate is then unguarded); on Linux there is no kernel guard. I did neither.

## 4. "collect removes quiet unmounted retired birth partitions …": the rule changed on purpose; the main test is stale

- `meshRetainedVerdictV1` (41): "then it waits: … moved less than `retainedFloorMilliseconds` ago (`recent`, at any free space); … else the partition in its name decides … Every name the table does not know (`birth-`, `torn-`, another partition) stays." Code: `return keep(kind==="keep"?"state":"unjudged");`. Policy: `retainedFloorMilliseconds` 86400000, `retainedNamePattern` `^(?:birth-|torn-)|-stranded-[0-9]+$`.
- `retained-births.md`: "`birth-<digest>` … a whole partition folder, possibly with its image"; "everything else: keep until somebody decides". Its fixture `🗑️retained.json` has `birth-3f2a9c0d1e4b` `kept` / `unjudged`.
- `birth-aaaa` of the case was just created, so its move (ctime) is seconds old: `recent`; 24 h later `unjudged`. Not a lost part: `retained-births-stage` never carried the main test, and every stage looked at holds the old assertion.
- Change (added): the removable folder is now `l-stranded-<now − 25 h>` (class `derived`; its age comes from the name, no clock trick); `birth-aaaa` stays in the case and must be kept; `use:()=>({state:"free"})` stands in for `lsof` and the leases.
- Checked: `meshRetainedVerdictV1` of the joined text with the joined policy gives `birth-aaaa` kept (`recent`; at 25 h `unjudged`), `l-stranded` removed (`derived`), `birth-bbbb` kept (`young`), `birth-cccc` kept (`mounted`). The case itself was not run.

## State of the changes

- `join-gate-41.py`: two blocks marked `ADDED 29 December`. The first edits the joined main test (cases 2 to 4; each old text must be found once, else the join stops), the second copies gate-restore into the CHECK form.
- Checked: the script compiles; the first block applied to a scratch copy of the joined main test finds every text; the result transpiles (`bun build --no-bundle`). No type check, no test run.
- The rebuild changes the checksum of the joined text, so the agreed one in `FAST-LANDINGS-AND-TESTS/🗑️generated/mesh-one.sh` no longer matches.
- Expected after the rebuild, assumed: 58 pass, 0 fail, 1 more skip.
