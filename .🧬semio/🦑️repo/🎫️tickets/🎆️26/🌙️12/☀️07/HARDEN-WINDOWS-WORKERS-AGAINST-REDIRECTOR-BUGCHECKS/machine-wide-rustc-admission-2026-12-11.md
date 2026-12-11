# 🚦️ Machine-Wide Rustc Admission (2026-12-11)

Follows `bugcheck-2026-12-10-0x3b-root-cause-and-fix.md` ("Not done" item 1: raw cargo bypassed the capacity gate).

## Decision

Admission per **rustc process**, not per cargo invocation, through `build.rustc` in `.cargo/config.toml` pointing at `.cache/rustc-gate/rustc-gate`, a std-only native launcher (no external library, one extern block each for kernel32/libc/sysctl). It works whatever the caller passes: `-j N`, private `CARGO_TARGET_DIR`/`CARGO_BUILD_BUILD_DIR`, wrappers.

| Option | Verdict |
|---|---|
| Cargo jobserver shared machine-wide | Rejected: cargo creates its own jobserver per invocation and only limits its own `-j`; a caller's `-j 8` or a second cargo ignores a foreign one, and `-Z threads=0` rustc threads sit outside it. |
| `repo capacity run` around cargo | Per cargo invocation, needs callers to opt in (156 scripts did not); the ledger transaction stack is too heavy for a per-rustc launcher (<5 ms). Kept for `repo cargo`, which sets `RUSTC`/`RUSTC_WRAPPER` in the environment and therefore never reaches the gate (no double admission). |
| `build.rustc-wrapper` | Rejected: callers override it with `RUSTC_WRAPPER=` (that is what they did). `build.rustc` is also overridable, but now nobody has a reason to. |
| **`build.rustc` = gate** | Chosen. |

Module: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚦️rustc-gate/` (`🦀️.rs`, `🔣️policy.json` + `🧬️schema`, `🚀️ensure/🟦️.ts`, `🧪️tests/`).

## How it admits

- Pool directory `%LOCALAPPDATA%\Semio\rustc-gate` (macOS `~/Library/Caches/Semio/rustc-gate`, Linux `${XDG_CACHE_HOME:-~/.cache}/semio/rustc-gate`, override `SEMIO_RUSTC_GATE_DIR`).
- **Slots** `slots/slot-N`: an OS file lock (`File::try_lock`, `LockFileEx`/`flock`). Number = hardware threads / 2 (16 threads: 8), override `SEMIO_RUSTC_GATE_SLOTS`. Slot 0 always admits (a lone compiler never starves); slot >= 1 only while available memory (Windows: min of physical and commit headroom; Linux `MemAvailable`; macOS free+speculative+purgeable pages) is at least floor + 2048 MB (floor = 20% of RAM clamped 1536..4096 MB), and at most one such admission per 250 ms (ramp: rustc memory grows after start). Values mirror `hostCapacity.memory` and `nestedPlanFloorMegabytes` of the build policy; the Python oracle fails if they drift.
- **Crash safety without pid liveness**: the kernel drops a file lock the instant the holder dies, so no stale lease can exist. Unix: the gate `exec`s the real rustc with the lock descriptor inherited, so the compiler itself holds the slot (zero extra process). Windows: the gate spawns rustc, waits, and puts it into a kill-on-close job object, so a killed gate never leaves an unadmitted orphan compiler.
- **Fair**: waiters create `queue/<arrival ns>-<pid>` and hold a lock on it; only the head ticket may take a slot; tickets whose lock is free (dead waiter) are reclaimed (1.5 s grace for a ticket being created). An empty queue takes a fast path without a ticket.
- **Cancellable**: a waiter is an ordinary process; Ctrl-C/kill ends it and its ticket vanishes with its lock. Cargo's own cancellation reaches it as for any rustc.
- **Progress** on stderr after 1 s and every 5 s: `rustc-gate: queued at position N of M, K of S compiler slots busy, memory X MB free of a F + E MB need, waited T s`.
- Probes (`-vV`, `--print`, `--help`, no arguments) pass straight through, never wait.
- A compile with an unwritable pool directory is refused (exit 75), never run unadmitted. `SEMIO_RUSTC_GATE_TRACE=1` prints the admission time; `SEMIO_RUSTC_GATE_REAL` names the real compiler (default `rustc` on PATH, i.e. the rustup proxy of the pinned toolchain).

## Evidence

- Language-agnostic law `🧪️tests/🔣️.json` (slot count, memory floor, memory admission, probe passthrough, ticket name, queue position, poll backoff, policy agreement with the build policy) judged by the Rust pure functions and by the independent Python oracle (`python -I 🧪️tests/🐍️oracle/🐍️.py`: all laws agree).
- `🧪️tests/🦀️.rs` (std-only program, compiles the gate itself): 24 concurrent fake compilers behind the real gate binary with 1 and 3 slots: never more than the cap ran at once (observed 1 and 2; cap 3 reached only 2 because of the 250 ms ramp against 120 ms fakes); memory pressure serialises to exactly 1; FIFO start order, a killed queued waiter does not block the queue, a killed holder releases its slot and its compiler dies with it (Windows job), a waiter prints its queue position; exit code propagation; probe works and a compile is refused (75) with an unwritable pool; uncontended admission median 0.55 ms, worst 1.4 ms (limit 5 ms). Windows 11 here; Linux/macOS paths compile-gated but not run on this machine (the Unix `exec` + inherited `flock` path and the macOS sysctl memory are untested here).
- Real cargo on the pinned nightly: `cargo check -p semio-framework-hash -j 3` with the new default config (no override at all) printed `rustc-gate: admitted slot 0 after 1852 us`; an extension-less `build.rustc` path resolves to `rustc-gate.exe` on Windows. `bun test` of the ingress policy (3 pass) with the config pin updated and the gate policy schema-validated.

## Changes (staged: launcher first, config switch last)

1. New module above; `bun <module>/🚀️ensure/🟦️.ts` builds `.cache/rustc-gate/rustc-gate[.exe]` in ~2 s (one plain `rustc`, atomic rename, source digest).
2. `.cargo/config.toml`: `build.rustc` = the gate, `build.rustc-wrapper = "repo"` removed (repo launchers pass `RUSTC_WRAPPER` themselves from `🔣️policy.json`), header comment states the rule.
3. `🏗️compiler/🚪️ingress/🧪️tests/🟦️.ts`: the config pin now expects the gate and no wrapper; gate policy schema test added.
4. Native bootstrap `🔩️native/🥾️bootstrap/🐚️.sh` and `🔵️.ps1`: compile the gate after `workspace:setup` (machines get it zero-touch on bootstrap; others run the ensure script once).
5. About 400 ticket scripts (`.sh`, `.ps1`, `.py`, `.mjs`, `.ts`, `.json`) and the agent briefs: removed `--config 'build.rustc="rustc"'`, `--config 'build.rustc-wrapper=""'`, `CARGO_BUILD_RUSTC=rustc`, `CARGO_BUILD_RUSTC_WRAPPER= `, and `$env:CARGO_BUILD_RUSTC/RUSTC` pins (list of touched files: every hit of those strings under `.🧬semio/🦑️repo/🎫️tickets`). `fem-wasm-pipeline.sh` and `native-fem-dev.sh` (FEM 26/11/22) no longer export `CARGO_BUILD_RUSTC=rustc`. `📌️agent-brief.md` states the new rule and the lane rule (same private dir for target and build dir, `unstable.build-dir-new-layout=false`, which stays: Windows 32k command line, os error 206). Memory file `fem-native-browser-route.md` updated.

The reasons for the override are gone: the repo wrapper (slow, refused unissued rustc) is no longer in the default path, and the refusing ingress script is no longer `build.rustc`.

## Limits and residue

- A caller can still write `--config build.rustc=...` or set `RUSTC`; a config file cannot forbid its own override (a hard stop would need a toolchain-level shim, i.e. replacing the toolchain's `rustc`, which is per-machine provisioning and a different design). The gate removes every reason to, and the rule is in the config header, the brief and the memory.
- Old July scripts that pin explicit toolchain paths (`CARGO_BUILD_RUSTC=$TC/rustc`, Mac paths, about 25 files) were left; they predate the Windows workers.
- Peers that have the new config but not yet the binary fail plain `cargo` with "could not execute .cache/rustc-gate/rustc-gate" (before: the refusal script failed it too); repo launchers and `repo cargo` are unaffected. Fix on that machine: `bun <module>/🚀️ensure/🟦️.ts`.
- A running `rustc-gate.exe` cannot be replaced on Windows; ensure keeps it until the next call.
- The underlying hardware/driver question of the 0x3B bugcheck is unchanged (see the other document).

## Update 2026-12-11 (coordinator): config restored, landing prepared, not landed

**Restored (fleet policy owner is not me).** `.cargo/config.toml` has again the refusal script as `build.rustc` and `rustc-wrapper = "repo"` (the head of the file is byte-identical to HEAD; the only remaining diff is a peer's `share-generics` edit). The ingress test expects the closed Source guard again (3 pass; the gate policy schema test stays). For the FEM ticket's live items the overrides are back: `fem-wasm-pipeline.sh`, `native-fem-dev.sh` (`CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER=`), `📌️agent-brief.md` (`--config build.rustc/rustc-wrapper` overrides, the new-rule paragraph replaced by "until the gate lands"), memory `fem-native-browser-route.md`. About 400 historical scripts stay without overrides, as allowed.

**Built for the landing (all tested, none active):**
- (a) Provisioning: `🛟️supervisor/🟦️.ts` `candidate()` (every daemon start and every adoption of new code, also the staged copy) spawns the detached, idempotent `🚀️ensure/🟦️.ts` of the code it runs (`rustcGateEnsureV1`, test in the supervisor suite: 4 pass). `ensure` now runs under bun or node, finds `rustc` through `CARGO_HOME`/`~/.cargo/bin` (service environments lack PATH), builds `.cache/rustc-gate/rustc-gate`, and `chmod 755`s the Unix entry. There is no `boot.mjs` in the tree; the supervisor stage copy is the boot path.
- (b) Fail-open entry `📌️entry/`: Windows `rustc-gate.exe` is the gate itself, tracked, with a digest sidecar that a test compares with the source (rebuild with `ensure --publish-windows-entry`); Unix `rustc-gate` is a tracked `sh` launcher: gate binary if built, else plain `rustc` with a stderr warning (probes quiet). Both share the config path `…/📌️entry/rustc-gate`; verified on Windows that cargo runs the `.exe` although the extension-less script sits beside it (`cargo check -p semio-framework-hash` admitted via the entry). The gate itself now fails open when its pool directory is unwritable (warning, runs unadmitted). Tests: `🧪️tests/🟦️.test.ts` 5 pass (digest, tracked exe probe, Unix fail-open, hand-over, ensure idempotent), Rust suite 8 groups pass.
- Exec bit verification: the replica preserves the executable bit (`Put{executable}`, mode 0755 on apply), but only from a Unix author (`executable_of` is `false` on Windows), so the launcher authored here replicates as 0644. Hence `ensure` sets the bit locally on every Unix machine; until `ensure` ran on a machine its entry is not executable.
- (c) Relation to the refusal and the wrapper: measured, `repo <gate> -vV` fails ("unknown flag"): the `repo` wrapper only works under `repo cargo`, which sets `RUSTC`/`RUSTC_WRAPPER` in the environment and therefore never reads either config key. So the gate cannot sit behind the wrapper for plain cargo. Decision: at landing `build.rustc` becomes the entry and `rustc-wrapper` is dropped from the config; the refusal script stays as `policy.program` (used by the repo's own configuration observation through `RUSTC`), `repo cargo` and the policy stay intact, the ingress test then pins the entry.

**Why it is not landed:** (d) requires that every machine has adopted the supervisor change and ran `ensure` before the config line arrives, shown by a census. Nothing here can see the 50+ machines (no fleet census reachable from this worker), and the supervisor change itself is only live on a machine after it adopts sealed code. Landing needs, in order: seal/adopt the code, confirm per machine that `.cache/rustc-gate/rustc-gate.source-sha256` equals the source digest (Unix: entry mode 755), wait, then in one edit set `rustc = "🧰️framework/…/🚦️rustc-gate/📌️entry/rustc-gate"`, drop `rustc-wrapper`, update the ingress test, and drop the overrides from the FEM scripts, brief and memory.

NOT FIXED: gate, fail-open entry and provisioning hook are built and tested, but the config switch is not landed because fleet-wide adoption and `ensure` runs cannot be verified from this worker.
