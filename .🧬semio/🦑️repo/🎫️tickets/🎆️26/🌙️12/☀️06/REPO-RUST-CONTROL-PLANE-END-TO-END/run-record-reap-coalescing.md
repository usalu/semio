# Coalesce native run-record recovery on startup

Native run startup reaps before creating or announcing its run record. The previous reaper checked the 30-second marker and then scanned historical records before writing the marker. With overlapping native opens, every caller reaching the expired marker before the first sweep completed could repeat the same directory walk, record reads and process checks.

The run-record owner now claims a dedicated physical `.reap.lock` with the existing `PhysicalLock` crate, then checks the throttle again while holding the claim. A contending opener immediately yields the sweep to its current owner and continues its normal startup. The existing terminal owner checks and publication are the same for the opener that gets the claim. An interrupted scan releases the OS lock without updating the marker. An explicit native force operation can still bypass a fresh marker when it owns the claim. The persistent lock file stays separate from the timestamp marker. The selected owner still performs the existing foreground scan.

## Disposable concurrency fixture

The fixture creates 3,072 running records and one previously cancelled record in a ticket-owned ledger. One native reaper is paused on its first live owner observation. Five followers open that same expired ledger together while this first owner is held. The fixture records process observations per role, follower return times and terminal publication. It verifies exact death evidence for one record, preservation of a missing process observation as running, preservation of the already cancelled record, one abandonment log append, and the normal completed-marker throttle.

| Run | Follower observations | Worst follower return | First-owner observations | First-owner fixture elapsed |
| --- | ---: | ---: | ---: | ---: |
| `20261216T135101521Z-1105-sb44ti`, original sweep | 15,358 | 251.830 ms | 3,071 | 449 ms |
| `20261216T135219690Z-2812-01tss4`, coalesced sweep | 0 | 0.110 ms | 3,072 | 904 ms |

The first-owner elapsed value includes the fixture's deliberate pause and the wait for followers to return. Native recovery still reads the ledger once. The baseline swept the dead record in a follower before the first opener resumed, which accounts for one fewer first-owner observation. The two measurements occurred under different host conditions. They establish the removal of duplicate follower reads and waiting time in this fixture. They support no speedup claim for the first owner and do not locate the earlier historical pre-banner stall. The older startup audit documents that distinction in [Repo lightweight tool startup](pre-banner-tool-startup.md).

A second green case uses a real subprocess which exits during recovery before publishing the marker or releasing the claim deliberately. The next opener recovered the dead row, wrote the marker and retained forced recovery semantics. The [archive-backed native probe](run-record-reap-probe.py) ran the exact production reaper and recovery functions against the q606e72 archives with a 512 MiB grant. Both focused Rust laws passed on macOS. A separate [SQLite oracle](run-record-reap-oracle.py) reproduced zero follower scans, 3,072 owner reads and one terminal transition in run `20261216T135315423Z-4078-64fl9q`. No test used the live runs folder. Native Windows and Linux execution remain unverified.

## Scope

The native start path uses the claim. The TypeScript forced listing serves a separate reader and retains its existing recovery behavior. The original process-identity checks, transition state, log message and 30-second throttle remain in their current owner. No work was transferred to a detached worker or to a later stage.

The targeted source and manifest check `20261216T135416878Z-5158-5n1ip9` verified the physical lock crate path and parsed workspace lockfile, the lock-before-scan and marker-after-sweep order, the fixture path bounds and touched whitespace. The only run-record package lock delta versus the held q7 stanza is the existing internal `semio-framework-physical-lock` dependency. No full Cargo build was invoked.

- `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/📦️packages/🦀️rust/Cargo.toml` and `Cargo.lock`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/reap-concurrency.{rs,json}`
