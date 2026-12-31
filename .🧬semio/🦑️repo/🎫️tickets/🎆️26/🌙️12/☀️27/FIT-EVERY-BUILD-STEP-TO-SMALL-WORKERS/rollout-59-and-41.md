# 🚚️ Rollout of start program 59 and mesh 41

**Changed on 30 December, 17:48 (relayed by the main session as the user's word): nobody is asked to do a step at another Mac any more. What a machine needs, another machine does for it through the fleet.**
The part "start by hand at a silent machine" further below is a last resort that needs a person there. It is **not a plan**. The plan has to be: another machine restarts the service of a silent one through the mesh service, which is separate from the sync and keeps running (`🕸️mesh`), and puts the old start program back by a landing. What is still missing for that, a silent machine whose mesh service is silent too, is a task for worker-readiness and change-sets.


Read-only audit, 27 December, about 20:00 to 20:30. Everything below is **read**; nothing in the repo or on a machine was tried, no repo test ran, no other machine was contacted. (Only `pause-trial.py`, added later, was run, on made-up folders.) "Stage" means `~/.local/share/semio/entry-guard-stage` as it was then (`🟨️.mjs` sha `0880c0a7…`, `🩹️gate-restore` sha `53d6f994…`). It changed during the audit (a test was added at 20:06), so compare these before saying yes.

Paths are below `…/🤝️shared-worktree/🔁️replica/`. Short names: **boot** = `🥾️entry/🟨️.mjs` (live), **mesh** = `🧷️sidecars/🕸️mesh/🟨️.mjs`, **healer** = `🧷️sidecars/🚑️healer/🟨️.mjs`.

## 📌️ In short (no background needed)

**The ban on putting native files anywhere is the ONLY protection: the programs that run today start a native file laid into the daemon's place, and a running daemon writes the store's seal for its own binary (not proven for the exact sources: treat as yes).** Binary 1 runs on no machine until self-seal and self-promotion are out of it.

- **What:** two programs that install themselves. The **start program 59** starts and watches the file sync on every machine. The **mesh program 41** lets the machines manage each other. **Nothing is installed yet. No trial takes place tonight.**
- **Order:** (1) save the work set aside on g1-m14; (2) try both on that one Mac for a day with its syncing paused; (3) take the files out again, compare, sync on; (4) put in the healer's new check, then 59, then 41 for all machines, with no other mesh change between 59 and 41; (5) the hub last.
- **Interruption:** 59 stops each machine's file sync once, 46 seconds on the hub the one time it was measured; files were in step again after about 1 min 42 s. 41 alone restarts nothing. The trial machine is out of the shared work for the day.
- **Cannot be undone:** a machine never takes a lower number. 59 and 41 stay installed, on the trial machine too. Going back means a new number (60, 42) with the old content. What is put in for all reaches every machine that syncs.
- **You decide:**
  1. Saving g1-m14's set-aside work. It is urgent in any case: a clean-up of today's mesh program may delete it (part 10).
  2. Yes or no to the trial, and later to 59 and to 41.
  3. The hub. There is **no switch**: what is put in reaches the hub like everyone. It comes last only if its syncing is paused meanwhile, which also cuts off the people working on it (part 13).
  4. Nothing about "binary 1" now: the main session decided that it runs nowhere for the time being (`binary-1-conditions.md`).
- **If 59 fails:** a way back with the number 60 is prepared (`way-back-60.md`). It reaches all machines and needs your yes.

## ⚠️ Read this first

1. **An old healer installs mesh 41 with no check**, as soon as the file arrives (mesh:421-430 reads its own file from disk and compares only with the version it holds in memory).
2. **After that the same old healer can no longer repair it**: installed 41 is higher than its 39, so it returns at mesh:424. A mesh 42 then arrives only through the start program (hourly) or a healer restart.
3. **Start program 59 can seal an unchecked 41 as "verified"**: if the installed text already equals the worktree text, it seals it without asking it anything (boot:486).
4. **A broken mesh 41 is not put back by anything on the machine**, and the gate has no shell.
5. **59 turns on more than its own content** (last section): its start program obeys the hold on native installs, and on Macs like the hub the start program moves to the launcher.
6. **Only native daemons keep the old healer running.** The hub runs the native daemon.
7. **The hold `native` does not stop the fleet, before or after 59.** These install a promoted binary without asking it: an installed start program 57 (boot cycle and takeover); a **script daemon** (`🟦️.ts:4115` calls the upgrade with no hold); and, by a string search of the hub's binary of 21 December, the **installed native daemon** (no `file-missing`, `not-fleet` or `withdrawn.json` in it, so it seems to ignore withdrawals too). Only 59's start program and a newly built binary obey it. **So never promote a binary to try it: promotion reaches the fleet.**
8. **No trial of a new native binary, on g1-m21 or anywhere** (decided by the main session). Binary 1 runs on no machine, not as a service and not by hand, until self-seal and self-promotion are out of its source. The programs that run today would start such a file and seal it (`binary-1-conditions.md`). No hold is released.
9. **A restart can change whether a machine publishes.** 59 restarts the daemon. It is possible, not certain (part 10). Only a machine that publishes now is used for the trial.
10. **On most workers the mesh program flips today** between live's 39 (healer) and the sealed 39 (start program). 59 ends it; details below.

## 1. The way in one go

### Today: two writers of the mesh program (reported by worker-readiness from the workers' logs, checked in the code)
- The healer writes **live's** text every round (mesh:451-454). The start program's gate watch sees the change within 30 s and writes the **sealed** text back, because the number is the same (boot:1528-1539, restore at 431-449; installed boot: 1506-1513, 431). Its log line: "The installed gate differed from the sealed one and was put back".
- **Why it never settles:** only an install seals a newer text. The installed 57 differs from live's 57, so every `maintain` answers `refused-same-version` and returns **before** the gate step (boot:1682, :1685).
- The hub has 40, higher than its sealed 39, so it is kept (`newer-kept`).

**What 59 seals.** `install` calls `refreshGateV1` with its **own source folder** (boot:1685, :1701 → :465-466): the worktree's mesh for `maintain`, the snapshot's for the boot channel or `adopt`; never the old sealed copy. So from the worktree it seals **live's text of that moment** (after a check, or without one if the healer had already written it, boot:479), and the flipping ends. It does not end if the check refuses the text.

**Way A (one paused machine):** `entry-guard-stage` changes no mesh file, so the worktree holds live's 39 and that is sealed. If mesh **41** is laid into that worktree too: the healer writes 41, 59's install seals 41 (boot:479, a higher number; unchecked if the healer was first). `back` restores the files, but installed and sealed 41 **stay**: nothing lowers a number.

**Between 59 and 41.** A change of live's mesh text under the **same number** starts the flipping again: the healer writes, the gate watch restores. It ends at the next hourly `maintain`, which answers `current` and seals the new text, **provided live's start program files still equal the installed 59**. So the rule for that day:
- **No change to the start program files without a new number.** That is what makes the flipping permanent.
- **No mesh change lands between 59 and 41** (decided by the main session). One would cost about an hour of flipping.
- A **new** mesh number does not flip at all: the gate watch keeps a higher one.

### Who installs what

| Part | When it runs | Installs boot | Installs mesh |
|---|---|---|---|
| Healer (`fleet-mesh`) | every 60 s plus the round itself (healer:431, :432) | no | yes, no check (mesh:452-454) |
| Daemon `maintain` | native: 30 s after start, then hourly (`🏃️daemon/🛟️supervise/🦀️.rs` `entry_first`, `entry_every`, :384); script: at start and hourly (`🟦️.ts:4751-4752`) | runs `install` of the **worktree** program | yes, through `installV1`, with check (boot:1685, :1701) |
| Boot channel | every boot loop and every 5 min (boot:1547, :920) | only from a store pin with a higher number | through `installV1` |
| Gate watch of boot | every 30 s (boot:1528) | no | only restores or refreshes; keeps a higher version (boot restore rule, `newer-kept`) |

### Sequence on a worker (57 + 39), native daemon

1. Files arrive by replication (seconds, not atomic as a set).
2. **≤ 60 s:** the old healer copies mesh 41. No check. Its own code stays 39.
3. **≤ 1 h** (or at the next daemon start + 30 s): `maintain` runs 59's `install`: self-test, then files renamed into place, `boot.mjs` last, then `entry.json` (boot:1688-1701). Then `refreshGateV1`: 41 is already there, so it is sealed without a check.
4. **≤ 60 s later:** the running boot 57 sees the higher number (boot:924-926), sends SIGTERM to the daemon, waits up to 20 s (`graceMs`), exits 75.
5. `boot.sh` (more than 20 s of life) waits 1 s and runs itself again, now the new shim: images (≤ 180 s bound), runtime, `boot.mjs run`.
6. Boot 59 starts the daemon; sidecars start 30 s after it (`🗺️topology/🔣️.json:13`). The new healer holds mesh 41 in memory.

The hub (57 + **40**): step 2 does nothing (40 > 39). 41 arrives at step 3 or with the new healer at step 6, whichever is first. The first checks it, the second does not.

A **script** daemon also reloads itself on the code change (graceful reload, a short extra restart), and its healer is replaced because the hash covers the imported mesh file (`🧷️sidecars/🟦️.ts:68-80`, `:303`). It can still lose the race: the old healer may copy first.

### Can they overwrite each other or run together?
They can run together (separate processes, no lock). Each file is replaced by a rename, and both write the same text from the same worktree, so no lasting damage. Neither replaces a version higher than its own. One harmless race: the healer writes the schema before the program (mesh:451-454), and the gate watch may put the old sealed schema back in between.

### When does `mesh.mjs serve` use new code?
- **Gate calls:** at once. Each call is a new process (forced command in sshd, mesh:302, :1793).
- **`serve`:** not until it restarts by itself (crash, reboot, self-check escalation, mesh:1727-1764). macOS and Linux only start it when it is not running or the service file changed (mesh:358-359). Nobody restarts it for new code. On this hub it runs since 24 December.
- **Windows:** ends and runs the task whenever the service file changed or the state is not `Running` (mesh:360).

## 2. Interruption

Time without daemon: the coordinator's one measurement on the hub is 46 s, syncing after about 1 min 42 s. I did not check the logs; the numbers fit the code (20 s grace, 1 s shim wait, 30 s before sidecars). Bounds: stop ≤ 20 s, image attach ≤ 180 s, ready ≤ 900 s. Backoff 5 s doubling to 300 s only if the daemon fails.

| What | Effect | Why |
|---|---|---|
| Sync turn | cut; sent after the start | SIGTERM; the final publish happens only for a restart for new code (`🏃️daemon/🦀️.rs:683`) |
| `build-agent`, `build-scheduler`, `build-cache` | continue, then adopted | `outlives: true` (topology:14-16; `🚀️slots/🦀️.rs:341`) |
| `fleet-mesh`, `fleet-host`, `fleet-power`, `compile-health` | ended and started again | `outlives: false` |
| A machine call the healer is making | cut | it is in `fleet-mesh` |
| Push (publish) in progress | cut, redone after start | as sync turn |
| Landing (`repo land`) | its process goes on; replication waits | not a child of the daemon (unsettled, see end) |
| Remote job through the gate | continues | child of sshd, which belongs to the mesh service |
| Remote operation through the build agent | continues | agent outlives the daemon |
| Local build with a lease or slot | continues | child of the caller, not of the daemon |
| ssh session through mesh sshd | continues | other service; boot refresh does not touch it |
| AI turn using `repo` | continues | own process; replication and daemon reports pause |

## 3. Failure

### Start program 59 broken
Before writing, `install` runs a self-test (boot:1617, :1688). It calls `runBootV1` directly, so it does **not** exercise `main`/`run`, including 59's new `run` refusal.

| Case | Who notices, what happens |
|---|---|
| (a) fails at import | `install` itself cannot run, so it is not installed. If it got there anyway: ends < 20 s, shim tries the next runtime, then `boot.prev.mjs` (`🐚️.sh`, `run_one` and the program loop). Seconds |
| (b) ends at once, code 1 or 2, < 20 s | same: `boot.prev.mjs` runs |
| (b) exit 0 | shim exits 0; the service starts it again with 59, for ever (every 5 s on macOS). `boot.prev` is never tried |
| (b) exit 75 / 74 | shim runs itself again with 59 (75: 2 to 32 s apart) / waits for the lock holder. `boot.prev` never tried |
| ends after ≥ 20 s | shim ends; service starts 59 again. **No way back by itself** |
| (c) hangs before `state.json` | macOS/Linux: stopped after 90 s. 3 hangs in a row → `start-hung`, looks again every 1800 s. `boot.prev` is reached only if fewer than 3 runtimes hang first. On a protected Mac folder → `consent-pending`, never `boot.prev` |
| (c) hangs after `state.json`, or runs wrong | only 59's own watchdog; no way back |
| any case on Windows | `boot.ps1` has **no start watch**: a hang stays for ever |

`boot.prev.mjs` is never copied back. It only runs, and its refresh is off (boot:184). Every new service start tries 59 again.

**Reachable?** Yes: the mesh service is separate. Verbs `status`, `log` (reads `attempts.txt`), `restart-replica`, `adopt`, `sync-off` work without the daemon. There is no `shell` verb. Otherwise a person at the machine.

**Tests:** self-test refusal (`🥾️entry/🧪️tests/🟦️.ts:100`, `:643`), hang → `start-hung` (`🧪️tests/⏳️start-watch`), early exit → previous (`↩️fall-back`, **only in the stage**). None for a late crash, exit 0/75 loops, or Windows (`boot.ps1` is checked as text, `🟦️.ts:449`).

**Install from a snapshot (reported by change-sets, checked):** if 59 is installed from a pinned snapshot, the mesh program comes from that snapshot too, and an older text with the **same number** replaces the newer one. It is also sealed, so the gate watch puts it back over what the healer restores. **A snapshot is made from the shared version of that day, or not used.** Way A, with the stage laid into the checkout, does not have this.

### The new healer check while the text flips (`healer-check-before-replace-stage`)
Read in the stage (`🚑️healer/🚪️replace/🟨️.mjs`). On a flipping machine the installed text differs from live's at each round, so each round it: runs the candidate (`status`, `shell id`), installs, asks **again in place** (`status`, `shell id`), then provisions. A passed text is not remembered (`healer-check.json` is removed on success). So it is **four** runs of the mesh program, not two.

| Question | Answer |
|---|---|
| Load | **yes, it hurts.** A candidate folder has no `disk.json`, so its `status` does a fresh disk census, up to 12 s of disk walking (`statusCacheMilliseconds` helps only in place; mesh:1277-1282), in a child process, about every two minutes on most workers |
| Log lines | the two questions in place add 2 rows to `gate.jsonl` and 2 transcripts per round, one of them a refused `shell`. About 1400 a day; only 2000 transcripts are kept (mesh:1665), so **the records of real remote calls are pushed out within two days** |
| Kept copies | no harm: the replaced text is always the same sealed one, so **one** copy, named by its content; the limit of three is not used up |

**Smallest remedy:** remember the checksum of the text that last came up (a small file beside `healer-check.json`); if the wanted text has that checksum, install it without either pair of questions. A few lines in `healProvisionCheckedV1`, one test. 59 on all machines also ends it, but the check lands first.

### Can a gate call fail during a swap?
Each file is replaced by one rename. The order:

| Writer | Order |
|---|---|
| Healer today (`meshInstallLocalGateV1`, mesh:451-454) | schema → statfs reader → companions → program |
| Healer check (stage) | the same; then `provision` swaps the companions once more |
| Start program: restore (boot:447), refresh (boot:487) | reader → companions → schema → program |

- **Yes, briefly.** A companion **folder** is swapped by two renames (old away, new in; `🧩️gate-closure/🟨️.mjs:37-47`), **also when nothing changed**, on every provisioning. A call that starts in between fails at import: no JSON, a non-zero exit. That is so today on every machine.
- **Mixed pair:** a call that reads across a swap can get old program with new schema (healer), or new program with old schema (start program). With today's two 39s the second would make `collect` fail (`disk.heldEvidence` is missing in the sealed schema). It answers with an error, not with wrong data, as far as the difference shows.
- The window is the start-up of one process; I did not measure how often it is hit.

### Mesh 41 broken, start program fine
| Case | What happens |
|---|---|
| (a) at import | every gate call fails. The running `serve` keeps old code, sshd still listens, but no command works. If `serve` restarts (reboot, crash) it fails to start: **no sshd at all**, launchd retries every 10 s. A restarted healer cannot import it either |
| (b) ends at once | the same for gate calls and `serve` |
| (c) hangs | gate calls hang until the caller's timeout; a hung `serve` is "running" and never restarted |

- Nobody checks before the healer installs it. The start program's check (status answers, `shell` refused; boot:487-493) applies only when **it** installs.
- Nobody puts it back: `restoreGateV1` answers `newer-kept`. There is no previous copy of the mesh program.
- The daemon and replication go on, so a fix can arrive.
- **Get at it:** not through the mesh. A person at the machine, or an ssh server of the operating system if one is on.
- **Tests:** restore/`newer-kept` in `🧪️tests/🚪️gate.ts:77-110`. I found none for a broken program installed by the healer.

### A prepared way back (60 with the content of the installed 57, mesh 42 with old content)
Decided by the main session: the content **as installed**, not live's 57; the stage and its consequences are in `way-back-60.md`. Mesh 42 needs 42 in the program and in the schema (boot:484).

| Broken | Way it reaches | Works? |
|---|---|---|
| 59, fails early | `boot.prev` (57) runs the daemon → 60 replicates → `maintain` installs it | yes; then `restart-replica` so the shim takes `boot.mjs` again. The broken 59 becomes `boot.prev` |
| 59, crashes late but its daemon lives > 30 s | same `maintain` | likely |
| 59, no daemon at all | gate `adopt <digest>` of a snapshot with 60 (mesh:1149-1177): installs and restarts, no daemon needed | yes, if the gate works |
| 59, exit 0/75 loop or hang on Windows | only `adopt` | yes, if the gate works |
| mesh 41 | gate is dead, so only replication. A healer that started **after** 42 arrived installs it in ≤ 60 s. An old healer (39 in memory) does not. `maintain` of boot 59 installs it with a check, ≤ 1 h | yes on machines whose daemon runs and whose `maintain` says `current`; not with 57 and a changed live program (`refused-same-version` returns first, boot:1682) |
| both | 59 broken early **and** gate dead: replication → `boot.prev` 57 → `maintain` installs 60, whose refresh installs 42. No daemon: nothing | partly |

## 4. Windows and Linux

| | Windows | Linux |
|---|---|---|
| Service | task runs `boot.ps1` in a loop that restarts 5 s after any non-zero exit, plus a 1 min revive trigger (`🗺️topology/🟦️.ts:228-230`, `:245`, `:282`) | system unit → `replica.sh` → `boot.sh`, `Restart=always`, 2 s (`:261-266`) |
| After boot refresh | `boot.ps1` exits 75, the loop runs it again | shim runs itself, as macOS |
| Fallback | early exit → next runtime → `boot.prev`; **no hang watch, no consent state** | same as macOS |
| Mesh service | logon task, `mesh.cmd serve`; `mesh.cmd` has **no** closure heal that `mesh.sh` has (mesh:309-313) | systemd user unit; without a user manager a detached process that nobody restarts (mesh:359) |
| Replacing a running file | rename over it; `.mjs` files are loaded, so likely fine. A failed rename leaves a partial install that `verify` calls damaged. Native `repo.exe` is moved aside first (boot `stageNativeV1`) | rename, no lock |

Tests: entry tests set `platform` as a parameter; the shim tests run `boot.sh` with a fake `uname` through `sh`; `🧬️native.ts:167` returns early on Windows. `boot.ps1` is never executed by a test I saw. `build-system.yml:146-157` has Ubuntu and Windows runners; I did not check whether these tests are in them.

## 5. One machine first

### Short answer
There is **no switch**. There are **two ways without new code** that cover both installers, because a machine only installs what reaches it.

### What does not work
- **Holds** (`✋️holds/🔣️holds.json`, boot:1283-1303, `🔄️native/📤️publication/🦀️.rs:373-404`): only native binaries and build actions; boot and healer never ask them. Do **not** add a new hold name: today's readers reject unknown names and then hold **everything** (`file-invalid`).
- **Boot channel pins** (boot:234): the store's, so for the whole group, and only for the start program. The pin here is one snapshot with 57.
- **Policy, environment, topology roles:** I found nothing that stops an install. `SEMIO_FLEET_ENTRY_DIR` / `_MESH_DIR` only move folders.
- **Module hold, claims:** the module hold holds back a half edit at the sender for 120 s, not per receiver. I found no per-receiver filter in the replication (not searched to the last file).
- **`binary-rollout-stage`** is a stage for native binaries, not a step mechanism for these two. Native steps work by dwell and promotion (`promoted.json`, `withdrawn.json`), which have no counterpart here.
- **"Version line last":** works for the start program (same number, other content → `refused-same-version`, which is why live's changed 57 installs nothing). It does **not** work for the mesh: an old healer copies any change of the text.

### Way A: pause one machine and put the stage only there (recommended for now)
1. `mesh.mjs call <machine> sync-off` (mesh:723). It neither sends nor receives. The healer keeps running (`onRetired: run`).
2. A session **on that machine** writes the stage files into its worktree. (The gate cannot write files.)
3. Its old healer copies mesh 41 within 60 s. For 59 wait for the hourly `maintain`, or `call <machine> restart-replica` (then 30 s). `maintain` does not ask about sync (supervise `🦀️.rs:384`).
4. Check: gate `status`, boot 59, mesh 41, a restart of `serve`.
5. Before switching sync on again, put the stage paths back and compare (part 8), or the machine publishes the stage, which **is** the landing. `rebaseline` is **not** an undo: it keeps and publishes the stage text, because that text is new and in no journal. The installed 59 and 41 stay (never downgraded) and accept the later landing as `current` only if the text is identical; a different 59 is `refused-same-version`.

Covers the daemon's way and the healer's way. Needs no landing. Cost: one machine out of the shared work for the test.

The reverse (pause all other machines, land) also works, but costs far more, and a paused machine still follows a **store pin** with its boot channel.

### Way B: push one snapshot to one machine with `adopt`
`mesh.mjs call <machine> adopt <digest> --store <private store>` sends a sealed snapshot; the machine runs that snapshot's `install` (self-test, then mesh refresh **with** check) and restarts (mesh:1149-1177). Both become higher than the old healer's version, so it leaves them alone, and the worktree stays unchanged. This is the only way that also checks mesh 41. But **The snapshot must be made from the shared version of that day, with only the stage on top**, else its older mesh text of the same number replaces the newer one (chapter 3). I found **no command that seals an unlanded stage**, and `--store` must also hold the roster. Do not put such a snapshot into the shared store.

### The smallest clean switch (design)
**One replicated file**, for example `🔁️replica/🚦️rollout/🔣️.json` with a schema:
`{"version":1,"boot":{"version":59,"origins":["g1-m03"]},"mesh":{"version":41,"origins":["g1-m03"]}}`, where `origins` may be `"all"`.

- **Rule:** a machine installs a *higher* version only if the file names that version and its `originId` (`.cache/f/machine.json`) or `all`.
- **Safe default:** file missing, invalid, or other version → held. No `machine.json` (tests, first setup) → admitted, as `holdVerdictV1` does.
- **Release:** one edit of one shared file. No per-machine edit.
- **Status:** `mesh.json` gets `installer: {boot, gate, held}`; `status` already reports the boot version.

**Does old code respect it?**
- Start program: **yes**. Every way (daemon, boot channel, `adopt`) runs the **new** program's `install`, so the check inside `installV1` acts on old machines. It can ship inside 59 itself. Exception: an old boot's own gate refresh (rare path, boot:429-435) does not ask.
- Healer: **no**. Today's healer holds the old mesh code and copies any new text. So the first mesh rollout cannot be limited by code that lands with mesh 41. It needs a first step that the healers take up, then mesh 41.

**The first step, two variants**
1. *Healer only, installs nothing* (your plan): a new file beside the healer. Before `meshProvisionV1` it asks a candidate of the worktree mesh (`gate local status`); around it, it saves the installed gate files and puts them back if held or if the new one does not answer. No change to `mesh.mjs`. The price: a short moment with the new gate installed, and the check must live around an install it does not control.
2. *Cleaner*: add a port `admitGate` to `meshProvisionV1` (3 lines in mesh:421-455), used by the healer. It **changes `mesh.mjs`, so today's healers copy that text once** (still number 39, same behaviour).

Either way the healer must **restart** before 41 lands (part 6). And the start program's `refreshGateV1` must ask the same rule, else it installs 41 past the healer.

**Size:** rule file + schema + fixture (~60 lines), rule module (~30), `installV1` and `refreshGateV1` (~10), healer (~40), report field (~10), tests in TypeScript and Python (~100); Rust twins where the fixture is shared (`🥾️entry/🦀️.rs`, healer `🦀️.rs`). About 10 files, 250 to 300 lines. It can land without installing anything only with variant 1 and **without a new boot number** (the boot part then takes effect with 59, which is what is needed).

## 6. Does the healer restart by itself?

**Native daemon (the hub): no.** A running child is only checked for heartbeat and whether it is wanted (`🧷️sidecars/🚀️slots/🦀️.rs:269-285`). Its code hash is compared only when a daemon **claims** a child left by an earlier daemon (`:204-210`), and natively that hash covers **only `healer/🟨️.mjs` itself** (`🧷️sidecars/🦀️.rs:91`), not imported or new files. The native daemon restarts for a new **binary**, not for new TypeScript (supervise `🦀️.rs:296-303`). The healer does not watch its own files (healer:389).

It starts fresh when: the daemon stops normally (boot refresh, `restart-replica`, directed restart, because `outlives: false`), or its process dies. After a killed daemon it is adopted if `healer/🟨️.mjs` is unchanged.

**Script daemon: yes.** It reloads on the code change and retires a child whose import closure changed (`🧷️sidecars/🟦️.ts:199-204`, `:303`), so a new **imported** file is enough.

**So for the first step:** land it, then `restart-replica` on each native machine (a lower-cost restart than a boot change, but the same cuts as part 2). Change `healer/🟨️.mjs` itself, not only a new file.

**Seeing it in the reports**
- Today only indirectly: `origins/<id>/sidecars.json`, role `fleet-mesh`, `startedMs` after the files reached that machine (the hub now: started 27 December 11:31 UTC). It does not prove which code was read (a fallback code tree would be old).
- `attest.json` names the daemon's code, not the healer's. `sidecar-code.json` lists only the build roles (agent, scheduler, cache, graph, pool, ready, spool, health).
- Clean: the new healer writes a field, for example `installer: 1`, into `origins/<id>/mesh.json` (healer:431). The schema is closed, so add it there too. Present = new code runs. The readers I found take only `probes`.

## 7. What 59 switches on
One list only, at the end: "For the user: what any number above 57 switches on".

## 8. The paused day, receiving, and the way back

### Work done by a person on the paused machine
It stays on that disk only: not sent, and not held anywhere else. The replica's record of what it applied does not move while paused (the loop publishes and follows only while sync is on, `🏃️daemon/🦀️.rs:81`, `:496`). The hub's changes pile up in the journals and reach the machine only after sync is on.

**Sync on without a marker:** in one turn publishing runs before following (`:527-607`). For a path changed on both sides several guards apply (merge, keep local, conflict record). I could **not** settle that none of them lets the local text go over the hub's newer one. Do not switch on that way.

### What `rebaseline` (receive only) does
The gate writes `.cache/f/boot/rebaseline.json` and restarts the replica (mesh:914-927). Nothing is published until it has every journal and compared every path. It can only run with sync **on**.

| Local state | Result |
|---|---|
| untouched, hub changed it | takes the hub's text |
| edited here, hub did not change it, never published | kept, published after the marker is lifted |
| edited here **after** the hub's change (by file time) | kept: merged with the hub's (your copy under `lost/`), or held as a conflict with your file in place |
| edited here **before** the hub's change | the hub's wins; yours is copied to `.cache/f/lost/` with a manifest, and a conflict record if it was never published |
| new file, hub never had it | kept and published |
| old published text (for example yesterday's put back) that differs from the hub | set back to the hub's; copy under `lost/` |
| **deleted here** while the hub has it | brought back. The delete is lost; there are no bytes to keep, only a `stale-base-write` notice |
| hub deleted it, edited here before the marker | removed, copy under `lost/` |

(`⚙️engine/🦀️.rs:480-494`, `../🎣️tiers/🦀️.rs:682-686`, `🛬️engine-follow/🦀️.rs:348-366`, `:469-496`, `:636-665`, `🔄️engine-refresh/📮️publish/🦀️.rs:479-495`.) So nothing with bytes disappears without a copy; only local deletes are undone quietly. How long `lost/` is kept I did not check.

### `back` with yesterday's text: right
Yesterday's text with its old file time is exactly what the replica's record says is applied. So the machine shows no local change, and the hub's newer text arrives as a normal update. The hub's text of today, written while paused, would be a local change against that record, and could be old again an hour later. `back` therefore restores the saved state.

### The right order
"Compare, receive, compare, sync on" cannot run as written: a paused replica receives nothing. So:

For the trial machine, which publishes normally:

1. `back`, while paused and **before** any marker (a file written after the marker counts as an edit).
2. `wanted` here, `list --paths` on the hub, `compare --hub-moved-ok` here. Exit 0 = nothing here differs except what only the hub changed in the stage paths or added beside them.
3. Gate `rebaseline` (still paused).
4. `sync-on`. It receives first and publishes nothing until the marker is lifted.
5. When `.cache/f/boot/rebaseline.json` is gone, look at `.cache/f/lost/` and the conflict records.
6. `state-compare`: receiving on, publishing as before.

### `pause-trial.py` (same folder; tests in `pause-trial-test.py`)
The commands and their order are in part 10. `list` runs on the hub and answers only for the paths it is asked.

**What it does.** `before` saves the shared text of the stage paths and sets a **mark**: the time of the pause (`.cache/f/sync.json`). It lists nothing else. `wanted` and `compare` then take all stage paths by checksum, and whatever else has a modification **or status change** time after the mark (a few seconds earlier, to be safe). Ignored and local paths are left out as before. The names of every changed folder are compared with the hub's names of that folder, so a deleted file shows up as "only on the hub". A folder that was renamed or moved is searched to its leaves.

**When it refuses to judge:** the machine restarted since `before`, or the clock was set back. A file changed after such a step can carry a time from before the mark, and would be missed without a word. Then run `wanted` and `compare` with `--everything`, which asks for every shared path.

**What it cannot see:** a clock set back and set right again between two commands; a folder moved over another of the same name **and** changed, with older files more than one level down. A folder or file the replica received in the last seconds before the pause is compared too; if the hub changed it again, it shows as a difference and a person looks.

- It refuses: `state` on a machine that does not publish (attestation in the store), has no native daemon or carries a receive-only marker; `before` without a noted state; `put` without the record; sync not paused, or a pause marked `temporary` (the healer lifts that one); the hub; no machine record; a second `before` into the same folder; unsafe or unshared stage paths; a stage path that holds a third text.
- `--hub-moved-ok` accepts two things only: a stage path that is back to its saved text while the hub changed it (needs the hub's answer given to `before`), and a name the hub added beside the stage paths.
- Two stages may hold one path only if the second is built on the first (mesh 41 on the healer check).
- `--backup` takes `{"version":1,"originId":"<machine>","complete":true,"compared":true}` or `{"version":1,"originId":"<machine>","nothingUnsent":true}`. Who checks "nothing is unsent", and how, is not defined by any tool; the script only reads the record.
- Outside the stage paths it writes only temporary files under `.cache/f/tmp/pause-trial` and its state folder. It never switches syncing.
- Names are judged as before: a file with U+FFFD, invalid UTF-8, or a count or checksum that does not fit is refused as a whole; names that differ only in U+FE0F are a finding of their own.
- Tried only on made-up folders.

**Time and memory.** The old script listed everything: at real size (407,242 files) `list` took 20 minutes and 1.7 GiB. The new one was measured only on a made tree of 20,000 small files, on the hub at a load of about 68:

| Step | Time | Processor time | Memory |
|---|---|---|---|
| `state`, `before` | 2 s each | under 1 s | 25 MiB |
| `put`, `back` | under 1 s | under 1 s | 25 MiB |
| `wanted` | 24 s | 2 s | 25 MiB |
| `list --paths` (101 files) | 2 s | under 1 s | 30 MiB |
| `compare` | 15 s | 2 s | 27 MiB |
| `wanted` / `list` / `compare` with `--everything` | 34 / 83 / 102 s | 5 / 10 / 13 s | up to 134 MiB |

`wanted` and `compare` still visit every shared folder and file, but read no content. A full checkout holds about 25 times as many entries, so **count several minutes for each**; this is scaled, not measured (the disk had less than 34 GB free).

## 9. 59 comes with live's `boot.sh` (decided)
59 needs nothing from it, and `installV1` would accept either text from one source folder (boot:1665-1684). The main session decided to ship live's shim, so the published work stays. Its effect is part 12.

## 10. The trial machine and its steps

### Which machine
Decided by the main session: a Mac with the native daemon that **publishes and receives normally**, at most a few minutes behind, with nobody working on it, and its own work saved or nothing unsent. Machines whose publishing is off are out: m01, m02, m06, m17, m20.

**g1-m17 is out** for that reason. A restart can switch its publishing on, and then its old unsent work goes out; a paused trial cannot promise otherwise.

**The only candidate by the data is g1-m14** (main session; its attestation in the store said `publishGround: ok`, syncing on, at 22:25). It is free only when the work set aside there on 24 December is saved completely.

### Can the trial destroy the tree in `.cache/live-tree/view`? **Yes, here.**
The trial's own steps do not, but a clean-up of the mesh program can, and it runs with or without the trial.

| What | Touches `.cache/live-tree`? |
|---|---|
| installing 59, the restart, `boot.sh` | no. `boot.sh` only writes a marker file into `.cache` and excludes `.cache` from Time Machine, **so there is no Time Machine copy** (`🥾️entry/🐚️.sh`, `hygiene`) |
| `sync-off`, `rebaseline`, `sync-on`, `pause-trial.py` | no. `.cache` is neither shared nor compared |
| **the mesh program's disk clean-up (`collect`)** | **yes.** It removes folders directly below `.cache` that no area of the cache ledger claims (`🕸️mesh/🟨️.mjs:1418-1468`, called at `:1596-1598`). `live-tree` is claimed by none and protected by no list (`undeclaredProtected` is `b`, `f`, `c`) |
| who starts it | any healer, for a machine with less than 24 GiB free, at most hourly (`🚑️healer/🟨️.mjs:126`); the gate verb `collect`; `mesh.mjs collect` |
| `repo cache gc` | the same ledger rule for undeclared folders (`📚️library/🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts:479`) |
| mesh 41 | does not change this rule (its changes are about `.cache/b`) |

**When it goes:**
- less than 28 GiB free: if nothing inside was written for **7 days**;
- less than 24 GiB free: already after **30 minutes** without a write, if it holds 128 MiB or more;
- it stays if a running process holds a file in it (a working directory alone does not count), or if it is a mounted volume.

The age is the newest modification time inside. A tree copied with its times kept can count as old today. **So saving it stays a condition, and it should be saved now.** I did not check m14's free disk or how the tree was made.

### Whether a restart changes the publishing
It is possible that a restart switches publishing on or off, not certain: two machines were started anew and stayed silent, and what decides it is not known. By the code a daemon asks the store at its start for the seal of its binary. `state` prints `seal for the binary in the store`. **If it is not `True`, stop and ask:** the restart could switch publishing off.

The installed native program writes no `publish-blocked` finding into `health.json` (the text is not in its binary). The script therefore reads `publishGround` from the machine's attestation in the store.

### Names
A list or saved state is refused as a whole if a path holds U+FFFD or is not UTF-8, or if its row count or checksum does not fit; the message names the first damaged path. Nothing is judged, deleted or restored from it. Copy the files between machines **as files**; do not build them from mesh replies, which can damage emoji names.

### The order
`<dir>`, `<w>`, `<a>` lie outside the worktree. Stage folders, in this order: `healer-check-before-replace-stage`, `entry-guard-stage`, `mesh-41-stage` (41 is built on the first; the script accepts that only in this order. Read on 27 December: 72 paths, all at their base on the hub).

1. The set-aside work is saved; the record for `put` exists.
2. On the machine, **sync still on**: `pause-trial.py state --state <dir>`. Read: publishing `ok`, native daemon `True`, seal `True`.
3. Anywhere with the stages and the worktree: `pause-trial.py wanted --stage … --out <w>`; on the hub `pause-trial.py list --paths <w> --out <a>`; copy `<a>` to the machine.
4. Gate `sync-off` (it marks the pause `deliberate`, which no healer lifts: `🚑️healer/🔁️loop/🟨️.mjs:56`).
5. At once: `before --state <dir> --stage … --hub <a>`.
6. `put --state <dir> --backup <record>`.
7. Then `restart-replica`: 59 installs within a minute of the start, and the healer starts again with its new check. A healer that is still the old one copies mesh 41 within 60 s of `put`, without any check. Look at the screen (part 12).
8. At the end of the day: `back --state <dir>`.
9. `wanted --state <dir> --out <w2>`; on the hub `list --paths <w2> --out <a2>`; here `compare --state <dir> --hub <a2> --hub-moved-ok`.
10. Exit 0: gate `rebaseline`, then `sync-on` (part 8).
11. `state-compare --state <dir>`. **Exit 1: `sync-off` at once.** Run it again after 15 minutes and after any restart.

If the machine restarted during the day, step 9 needs `--everything` (longer).

## 11. Receive only (`rebaseline`), in plain words
This is for a machine that publishes normally, as the trial machine does. It is not for a machine whose publishing is off: its marker would never be lifted.

- **What it does:** the machine first only listens. It sends nothing until it has all changes of the fleet and has compared every file.
- **What it takes in:** everything the others changed.
- **What it sets aside:** your own version of a file that others changed after you edited it, and old versions. The others' version takes its place. Your copy is in `.cache/f/lost/`, one folder for each file, with a small note of the original path.
- **What it keeps:** edits and new files that nobody else touched since. They are sent afterwards.
- **A file you deleted** comes back. There is no question and no copy, only an entry in the log.
- **Who sees your work meanwhile:** nobody, until the machine sends again. If it stops half way, it stays listening only.
- **How long on a real tree:** **there is no measured time** in the texts and logs this file names. I do not guess. (The times in part 8 are the check script's, not the replica's.)

## 12. The folder permission on the Macs
Read as text only. "Installed" is `boot.sh` on the hub; "live" is `🥾️entry/🐚️.sh`. Nothing was run and no permission or mark was changed.

### The mark
- **Where:** `~/Library/Application Support/semio/access/<first 12 hex of sha256 of the worktree path>/launcher.json`, `{version, sha256, root, at}`.
- **Who writes it:** a small probe job that macOS starts **as the launcher itself** (`~/.local/share/semio/launcher/bin/repo`), after it could list the worktree (`🔐️consent/🔎️probe/🟨️.mjs`, `writeLauncherMarkerV1` in `🔐️consent/🟨️.mjs:193-199`).
- **When:** `ensureLauncherConsentV1` (`🏗️composition/🌐️host/🍎️launchd/🟨️.mjs:126`), if the mark does not match. The one caller I found is the **script** daemon, at start and hourly (`🟦️.ts:4752`).
- **Old kind:** `sha256` of the launcher **file**. **New kind:** for a certificate-signed launcher, `sha256` of its **signing requirement** (`🔏️identity/🟨️.mjs` `identityDigestV1`), which survives a rebuild. The writer uses the new kind since 11 December; `boot.sh` reads it that way only in live (22 December). For an ad-hoc signed launcher both kinds are the same.

### What the new check does (live 48-62, loop 248-252)
It only compares. It never asks, never refuses and shows nothing: not equal means the next line.

| Certificate-signed launcher with | Installed shim (48-55) | Live shim |
|---|---|---|
| **old-kind mark** (most workers, as reported) | equal → **launcher** | not equal → **`repo`** from the PATH, then cached `bun`, then `bun` |
| new-kind mark (the hub) | not equal → `repo`, then `bun` | equal → **launcher only** |

So on most workers the new shim **moves away from the launcher**, and on the hub it moves **to** it.

- **A repeated question?** Not from the check. Which program may read `~/Documents` is judged against the **job's first program**, and children inherit it. The rendered service definitions start `SemioFleetHost` first (`🗺️topology/🟦️.ts:217`, `🏠️host/🟨️.mjs:20`), so `repo`, `bun` and the launcher all run under the host's permission. This is what the code comments say (`host.c`, `🧷️responsibility/🟨️.mjs`); I did not try it.
- **If the host lacks the permission** (old or new shim): macOS shows its question; the start writes no sign of life for 90 s, is stopped, and the shim writes `consent-pending` and tries again every 300 s with no other program. A question may then appear again at each try until someone answers. With nobody at the screen the daemon does not run; the mesh service is separate and stays reachable.
- **A script daemon** that sees a non-matching mark starts the probe job. If macOS already knows the launcher, it writes a new-kind mark silently. If not, a question "repo would like to access files in your Documents folder" stays until answered; it is not asked twice while the job runs, and it comes again after a logout or reboot. This is so today too, without 59.
- **Which program runs the daemon:** the shim only chooses what runs the **start program**. A native daemon is `entry/native/repo` in every case; a script daemon runs on the start program's runtime.
- **A machine whose service definition does not start the host** would be judged against `/bin/sh`, and then the choice can matter. Check the first line of the list in `tech.semio.fleet.replica.plist`.

### The hub
**Confirmed:** its mark equals the digest of the launcher's requirement (`678f437f…`), not of its bytes (`973aec85…`), so the installed shim does not accept it and `shim.txt` says `starting repo …`. With the new text the start program, and `boot.prev.mjs`, run **only** through the launcher (a file of 17 December, another binary than `~/.local/bin/repo` of 22 December). If it ends early there is no fall back to `repo` or `bun`. **Not tried.**

### For the trial on one worker
**Before:** the first program in the replica plist (host or not); whether the mark equals `shasum -a 256 ~/.local/share/semio/launcher/bin/repo` (old kind) or not.

**On the screen, at the first start with 59 and after one restart:**
1. Any question about the Documents folder: the **name** it shows (`SemioFleetHost`, `repo`, `bun`, other).
2. Whether it comes back after some minutes or after the restart.
3. Any question about the keychain (none is expected: the check only reads the signature).
4. Do not answer anything without the user's decision.

**Afterwards, as text** (in `~/Library/Application Support/semio/fleet/entry`, or the gate's `log` and `status`):
- `shim.txt`: `starting repo …` = `repo` from the PATH; `starting /Users/…/launcher/bin/repo …` = the launcher; a long path ending in `bun` = bun.
- `state.json`: `phase` (`running`, not `consent-pending` or `start-hung`), `bootVersion` 59, `child.native`.
- `ps -axo pid,ppid,command`: the `boot.mjs` process and the daemon under it.

## 13. The hub comes last

**By reading, nothing holds the hub back by itself.** Files put in for all reach the hub like every machine; its healer copies mesh 41 within a minute and its start program takes 59 within an hour.

- **Without new code:** gate `sync-off` on the hub, put the files in on another machine, watch the workers, then `sync-on` on the hub. The hub then receives nothing and sends nothing meanwhile, so whoever works on it is cut off; what was edited there is merged afterwards (part 8). Not tried.
- **With new code:** the rule file of part 5, which names the machines that may take a number. It needs its own landing first.

**Order when the trial went well** (each step needs the user's yes):
1. `healer-check-before-replace-stage`; restart the daemons so that the healers run it (part 6). It changes no mesh text.
2. 59 (`entry-guard-stage`). Watch until every machine that syncs reports 59.
3. 41 (`mesh-41-stage`). No other mesh change between 2 and 3.
4. The hub.

## If the start on the hub fails after 59

For a terminal on this Mac. **Every command is read in the code or in existing files, and none was tried.** `$E` is set by the first block and used by the later ones.

This sets two short names for the folders used below. You see nothing.
```sh
E="$HOME/Library/Application Support/semio/fleet/entry"; W=/Users/ueli/Documents/semio
```

This asks macOS whether the service of the file sync runs. You should see `state = running` and a `pid`. *(read, not tried: `launchctl print` as in `🗺️topology/🥾️provision/🐚️.sh:437`; label in `🕸️mesh/🧬️schema/🔣️.json:328`)*
```sh
launchctl print "gui/$(id -u)/tech.semio.fleet.replica" | grep -E "state =|pid =|last exit code"
```

This shows which program started it last. `starting repo …` means `repo`, a path with `/launcher/bin/repo` means the launcher. *(read, not tried: `🥾️entry/🐚️.sh:13`)*
```sh
cat "$E/shim.txt"
```

This shows the processes. You should see `boot.mjs` (or `boot.prev.mjs`) and, under it, `entry/native/repo`. *(read, not tried: part 12)*
```sh
ps -axo pid,ppid,lstart,command | grep -E "[b]oot(\.prev)?\.mjs|[e]ntry/native/repo"
```

This shows the start program's own account. `phase` should be `running` and `bootVersion` 59; `reason` says why not. *(read, not tried: `🥾️entry/🐚️.sh:32`)*
```sh
cat "$E/state.json"; echo
```

This shows the last reasons: failed starts, notes and the service log. *(read, not tried: the files are in `$E`; the log path is in the service's property list, written by `🗺️topology/🟦️.ts:219`)*
```sh
tail -n 20 "$E/attempts.txt" "$E/notes.txt" "$HOME/Library/Logs/semio-fleet-replica.log"
```

This restarts the service. It runs `boot.sh` again, which tries 59 first. No output means it was done. *(read, not tried: `🕸️mesh/🟨️.mjs:1027`)*
```sh
launchctl kickstart -k "gui/$(id -u)/tech.semio.fleet.replica"
```

This stops the service, so that nothing competes with a start by hand. The mesh service is separate and stays. No output means it was done. *(read, not tried: `🗺️topology/🥾️provision/🐚️.sh:406`)*
```sh
launchctl bootout "gui/$(id -u)/tech.semio.fleet.replica"
```

This starts the **previous** start program by hand, with `repo` and without the launcher, with the settings of the service. The terminal stays busy and closing it stops the sync; you should see the line that the daemon started. macOS may ask whether Terminal may read Documents. **Run the block above first.** *(read, not tried: how `boot.sh` calls it, `🥾️entry/🐚️.sh:246-249`; the command `run`, `🥾️entry/🟨️.mjs:1749-1758`; the settings, the `EnvironmentVariables` of the property list)*
```sh
cd "$W" && SEMIO_FLEET_ENTRY=boot SEMIO_WORKSPACE_ROOT="$W" SEMIO_LANGUAGE=en SEMIO_FLEET_GROUP=g1 SEMIO_FLEET_NFS_HOST=192.168.178.71 SEMIO_FLEET_NETWORK=192.168.178.0/24 repo "$E/boot.prev.mjs" run
```

This loads the service again after the two blocks above (end the hand start with Ctrl-C first). No output means it was done. *(read, not tried: `🕸️mesh/🟨️.mjs:1015`; if it answers that the service is disabled, `launchctl enable` on the same label comes first, `:1024`)*
```sh
launchctl bootstrap "gui/$(id -u)" "$HOME/Library/LaunchAgents/tech.semio.fleet.replica.plist"
```

### Putting the old start program back: a landing, **not a command on the hub**
- The installer never takes a lower number (`🥾️entry/🟨️.mjs:1679`). Going back means installing **60** with the content installed before 59.
- It is prepared: `~/.local/share/semio/way-back-60-LAND-ONLY-AFTER-59-stage`, described in `way-back-60.md`. Made, not tried. The older `WAY-BACK-from-the-new-start-program-stage` does not fit after 59.
- The files go into the shared worktree, which sends them to **every** machine. That is a landing for the integrator, after the user's yes. I give no copy command for it.
- Copying a saved `boot.mjs` back into `$E` by hand is not safe: the next hourly check installs 59 again from the worktree.

### What must not be done
- No `launchctl bootout` of `tech.semio.fleet.mesh`: it is how other machines reach this one.
- No `rebaseline` and no `sync-off` on the hub as a repair.
- No editing of files in `$E` and no `install` of an old program.
- No `stage-native`, `promote` or publishing of a native binary.
- No git command that changes the tree, and no deleting of anything below `.cache/f`.
- No start by hand while the service is loaded.

### A copy of the present start program, before 59
This copies the installed start program and the gate files into a new folder. It copies no keys (they are in the mesh folder, which is not touched). You should see two equal checksums. *(a plain copy; not tried)*
```sh
E="$HOME/Library/Application Support/semio/fleet/entry"; C="$HOME/.local/share/semio/start-program-before-59"; mkdir "$C" && cp -Rp "$E/boot.mjs" "$E/boot.prev.mjs" "$E/boot.sh" "$E/boot.ps1" "$E/entry.json" "$E/worktree" "$E/💽️statfs" "$E/🧩️gate-closure" "$E/gate" "$C/" && shasum -a 256 "$E/boot.mjs" "$C/boot.mjs"
```

## Where I differ from the coordinator's facts
- "Back to `boot.prev` only if 59 ends within 20 s": true, but not for exit 0, 74 or 75, and hangs depend on the number of runtimes.
- "A machine installs at daemon start or hourly": also when a store pin moves to a higher boot number (boot channel, 5 min).
- "No switch is known": agreed, but ways A and B exist.
- "46 s": not checked. The rest agrees.

## Not settled by reading
1. Which workers run the native and which the script daemon (decides part 6).
2. What writes `event-pins.json` and when it moves. If a landing moves it, it is a third installer.
3. A command to seal an unlanded stage for `adopt`.
4. Whether `repo land` or any other `repo` command needs the running daemon.
5. Whether a script daemon with sync off still runs its hourly `maintain` (way A on such a machine).
6. Whether `rebaseline` works while sync is off, or needs sync on first.
7. Windows: rename over loaded files; whether the task state reads `Running` on a German Windows (if not, `serve` restarts each round, mesh:349, :355).
8. Which of these tests CI runs on Windows and Linux.
9. Whether a person can reach a machine by a system ssh server.
10. How the other machines' launcher marks look (chapter 12).

## For the user: what any number above 57 switches on, each in one sentence

Sentences marked **(c-s)** are from the change-sets session (27 December, 20:50, at the main session's wish). The rest is from this audit (the former chapter 7). Where the two differed, the code decides and the addition says so. Read, not tried. Compared: the installed start program on the hub, live's, and `entry-guard-stage` (59).

### What a person can notice
1. **Native programs (c-s):** from then on a machine's start program no longer takes over a new native program of the file sync by itself while the hold for that is set, and today it is set for all machines. *Added:* nor does it fetch a missing one; a missing or unreadable holds file also counts as held; `stage-native`, the gate's `adopt` and a binary someone replaced on disk still work. **The daemons themselves do not ask the hold** (`hold-native-does-not-hold.md`).
2. **Folder permission on Macs (c-s):** the start checks by the signature of our launcher, and no longer by its checksum, whether macOS already allows access to the project folder; on the hub that fits, on the workers nobody has looked. *Settled by the code:* the check reads our own mark, not macOS; it only chooses which program runs the start program. Where the mark is of the old kind (most workers, as reported), the start **moves from the launcher to `repo`**; on the hub it moves **to** the launcher, with no other program if that one fails (chapter 12).
3. **Machine service, the mesh (c-s):** each install also compares the machine service with the shared version and replaces it unless the installed one has a higher number; as long as the shared one stays at today's 39, that changes nothing on a machine that syncs. *Added:* worker-readiness reports that 18 workers have no mesh text of their own, so this holds for them; the hub's 40 is higher and stays. Once 41 is shared, the same step installs 41, with its check.
4. **Short break (c-s):** each machine stops its file sync once and starts it again; on the hub that took 46 seconds the one time it was measured, and files were in sync again after about 1 minute 42 seconds. *Added:* helpers end and load the live code of that moment; builds and ssh sessions go on (chapter 2).

### What changes in how the start program may be used
5. `boot.mjs` without a command, or with an unknown one, prints the usage instead of starting the daemon.
6. `run` is refused unless program, entry folder and checkout are the installed ones, or both folders are named (the self-test does not cover this).
7. A daemon that ends asking for a restart while another one holds the lock now makes the service wait for that one, instead of restarting again and again.

### What changes inside
8. A new installed file, `🩹️gate-restore/🟨️.mjs`, holds the putting back of the mesh program; it now needs the folder to be named and does nothing without it. The install refuses a source that lacks the file.
9. `boot.sh` gets the command `identity-digest`.
10. The list of installed files (`entry.json`) must name the new file; a native binary built with the old list cannot read it, and the only use I saw then shows start program number 1 (**unclear** whether another use exists).

### What does not come with it
11. The busy exit code of the native daemon (75 → 74) changes only with a new native binary.
12. **A fall back switches point 1 off:** the previous program kept on the machine is the installed 57, without the hold check.

Comments, types, the schema of new tests and the tests themselves install nothing.

**One more case for point 3 (c-s):** if the start program is installed from a pinned snapshot in the store instead of from the machine's own files (the boot channel, or a push to one machine), the machine service comes from that snapshot too (`tree??from` in `installV1`). A text with the SAME number but older content then replaces the newer one, because only a higher number is kept. The healer puts the shared text back in its next round, if the file sync runs. So a snapshot for the trial should be made from the shared version of that day. *Settled by the code, and worse than that:* the install also **seals** the snapshot's older text, and the start program's gate watch puts the sealed text back over the healer's within 30 s (boot:1528-1539, restore rule at 431-449). The two then overwrite each other. It ends only when an install from the shared files seals again, which the hourly `maintain` does **not** do if the shared start program differs from the snapshot's under the same number.

### Which machines
- m05 and m12 do not sync (worker-readiness): files do not reach them. **This alone does not keep 59 from them:** the boot channel reads the store, not the worktree, so a pin moved to a snapshot with a higher start program would install it there, with that snapshot's mesh; a healer's `adopt` could too. Today's pin is a snapshot with 57.
- m04, m09, m13 and m19 have not answered for days; they take 59 when they return and sync.
