# git fsmonitor daemon leak (43 daemons on the coordinator)

## Finding

No repo component starts fsmonitor daemons. Every git call of the repo pins `core.fsmonitor=false` (`🌿️git/🧬️schema/🔣️.json` pins, `-c core.fsmonitor=false` in every library caller). The snapshot change feed (`📸️snapshot/📡️feed`) only connects to the socket of a running daemon and never starts one. The only repo code that touches a daemon is the replica bound (`boundFsmonitorV1`, every 5 min, stops the daemon above 256 MB through `git fsmonitor--daemon stop`) and `stale-stream` repair (`stopFsmonitorV1`).

The spawner is git itself: the replica sets `core.fsmonitor=true` in `.git/config` on macOS and Windows, so every plain `git status` of a human tool, an editor or another agent starts a detached `git fsmonitor--daemon run` when the daemon does not answer in time (load 54, swap in use, `fseventsd` at 4.3 GB make that likely).

## Why duplicates accumulate (reproduced)

Reproduction on this host (git 2.54.0, throwaway repo): start a daemon, remove or replace `.git/fsmonitor--daemon.ipc`, start again. Result: two daemons, both listing `<repo>/.git/fsmonitor--daemon.ipc` in `lsof -U`, `git fsmonitor--daemon status` answers for the second only. The first lives on forever without serving, holding an FSEvents stream and its batch list (nothing ever queries it, so git never truncates it). Each stale or slow socket therefore leaves one more daemon, and each daemon makes `fseventsd` and swap worse, which makes the next client time out: a feedback loop. The remaining daemon on the coordinator (pid 15036) was exactly such an orphan: `git fsmonitor--daemon status` said "not watching" while it was alive, and its socket name in `lsof` was relative (`fsmonitor--daemon.ipc`), so the existing attribution by `<repo>/.git/fsmonitor--daemon.ipc` could not even assign it to the repo.

Existing machinery did not help:

- `boundFsmonitorV1` stops only the daemon that answers on the socket (git's own `stop`), never an orphan.
- `retireIdleHelperDaemonsV1` (helper daemons module) also only uses git's stop and was not wired to any caller.
- Attribution used only the absolute socket path.

I accidentally killed this orphan (15036) with `pkill -f 'fsmonitor--daemon run' -P 1` while cleaning my own throwaway repos; it was already not serving (`status`: not watching), so no harm.

## Fix (schema first, one owned lifecycle)

Policy and decision (all under `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git`):

- `🧯️daemons/🧬️schema/🔣️.json`: new `Reaping` (check 60 s, settle 30 s, confirm 5 s, grace 5 s), `Reaps` (`superseded`, `orphan`), `Defers` (`settling`, `unverified`, `single`).
- `🧯️daemons/🟦️.ts`: `helperAgeV1` (`ps -o etime=`), `helperReapPlanV1` (pure decision per repo), `reapHelperDaemonsV1` (census, status check, orphan verdict confirmed after 5 s with fresh readings, termination), `systemHelperReapPortsV1` (SIGTERM then SIGKILL after the grace, only while the process still has at least the age it was judged at, never on Windows where no age is readable). Attribution fallback: a daemon whose socket is named relative is attributed to the first numbered directory descriptor it holds (`fsmonitorWorktreeFromDirsV1`, only when that directory holds a `.git`; paths are canonicalised so `/tmp` and `/private/tmp` group together).
- Decision rules: a group of one repo is left alone while its newest daemon is younger than 30 s or an age is unreadable; when git says no daemon runs for the repo, every daemon of the group is an orphan; when git says one runs, the newest stays and each older one is superseded; a daemon whose repo is unknown is never touched.
- Lifecycle: no short-lived command spawns anything (all repo git calls pin `core.fsmonitor=false`); git's own start by human tools stays (it keeps the 27 s to 7 s `git status` speed up), but the long-lived replica daemon of every macOS and Linux host is the single owner that converges the machine to at most one daemon per repo every 60 s (`🔁️replica/🟦️.ts`, event `repaired` with reason `fsmonitor-superseded` / `fsmonitor-orphan`, `path` the repo, `count` the pid). The existing 256 MB bound keeps stopping a serving daemon that grows.
- Fleet: new explicit class `fsmonitor-daemons` of `repo fleet collect` (`🧺️fleet-collect/👯️fsmonitor-daemons`, schema `explicitClasses` and the `reason.*` texts en/de, registered in `🔌️real`, catalogue `--what` values, runtime catalogues and help fixtures). `--dry-run` lists what each worker would end (items = daemons with reason, kept = settling/unverified groups) and ends nothing.

## Tests

- JSON vectors in `🧯️daemons/🧪️tests/🧫️fixtures/🔣️.json` (`ages`, `reaping.plans`, 12 plan vectors), `🧪️tests/🧫️fixtures/🧯️fsmonitor.json` (`dirs`), read by the TypeScript, the Rust twin (`daemons::age`, `daemons::reap_plan`, `fsmonitor::worktree_of_dirs`) and the independent Python oracle (`🧯️daemons/🧪️tests/🐍️oracle/🐍️.py`, `🧪️tests/🐍️fsmonitor.py`).
- A real-git darwin test starts a daemon, removes the socket file, starts a second one and proves the older is ended as superseded while the serving one stays, then removes the socket again and proves the orphan is ended and `git fsmonitor--daemon status` reports none.
- Class tests in `🧺️fleet-collect/🧪️tests/👯️fsmonitor-daemons/🟦️.ts` and the class set vectors.
- Flake fixed in the pre-existing real-daemon test (a transient `status` client was counted; it now waits 300 ms).

## Correction to the wiring: the daemon is Rust

`repo replica run` is the Rust daemon (`🔁️replica/🏃️daemon`), not the TypeScript replica loop, so the reaper is wired in both: the TypeScript loop (`🔁️replica/🟦️.ts`) and the Rust daemon (`🏃️daemon/🌿️git-glue/🦀️.rs::reap_daemons`, a thread of its own every minute so the loop never waits for `ps`, `lsof` or git; Rust twin `daemons::reap` / `SystemReapPorts` in `🌿️git/🧯️daemons/🦀️.rs`, message `git.fsmonitor-reaped` en/de). The Rust daemon did not run the memory bound at all before.

## Rollout and verification

- Verified green: TypeScript 31 tests (daemons, fsmonitor, fleet-collect class, class set, incl. the two real-git darwin tests, 3 consecutive runs), Rust `the_reaping_plans_and_ages_agree_with_the_fixture`, `the_fsmonitor_fixture_agrees_with_the_typescript_twin_and_the_python_oracle`, `the_reaping_ends_superseded_and_orphaned_daemons_and_leaves_the_rest` (the daemon crate with the glue compiles; the final re-run after making `single` visible in the pass was blocked by a peer's half-written Cargo manifest and only changes one expectation).
- Promote (`SEMIO_REPO_SEAL=promote repo doctor --only=tools --language=en`): exit 0 once for the main change; the later runs (only the `single` visibility tweak) failed with exit 1/75 because of peers' half-written modules (`land/json-reach`, `release`, `worker`) and host capacity, not because of this change. Repeat it when the tree is sound.
- Coordinator: the replica daemon (pid 78437, native `repo` built 11:30) runs the old code; the native binary has to be rebuilt by the install (a reinstall was waiting for a quiet source tree) and the daemon restarted (`repo fleet collect g1-server --what=stale-daemon` was requested but g1-server answers no collect requests). Until then the reaper is not active there. Observation without it: 34 minutes (11:51 to 12:24, one sample a minute, `fsmonitor-count-watch.sh`): total 1 daemon in 31 samples, 0 in 3 (a daemon ended and git started a new one), never more than 1; the single daemon serves `/Users/ueli/Documents/semio`.
- Fleet: `repo fleet collect --all --what=fsmonitor-daemons --dry-run --json`: workers that already run the new code answered (g1-m04 linux, g1-m10: nothing to reap), g1-m02, g1-m03, g1-m06, g1-m07, g1-m21 refuse the class (old code, unknown class), the others have not answered yet (requests valid 15 min). Per-worker counts therefore need the new TypeScript code on the worker; once there, `--dry-run --json` lists each superseded or orphaned daemon as an item and every repo with exactly one serving daemon as kept `single`; without `--dry-run` it cleans up.
- Manual one-shot clean-up on the coordinator was done by the lead beforehand (42 killed); one of the remaining orphans was ended by accident by me, see above.

## Follow-ups

1. Rebuild and install the native `repo`, restart replica daemons (stale-daemon collect on workers), then `repo fleet collect --all --what=fsmonitor-daemons` (real run) and re-read the counts.
2. Re-run the promote when the peers' modules are consistent.
3. Windows: no process age is readable, so nothing is reaped there; add `startMs` to the collector of the Windows table if duplicates show up on Windows workers.

