# g1-m02 fleet membership findings (2026-12-19)

Machine: g1-m02 (macOS arm64). Fleet verdict: `working, stage native (1/6)`, attempt 178, 11 failed and 7 stalled in 12 h. Not ready.

## Causes found
1. **Native stage hangs.** In the last attempt a `bun` child (pid 90034) used no CPU and printed nothing in phase `source.served`. The stage runner stopped it after 600 s, after about 32 min of the attempt (`.cache/f/ready/kills.log`). This is the repeating failure (7 stalled attempts). Root cause inside the child not yet identified.
2. **Overlapping attempts.** An earlier attempt failed with `HostCommitmentTargetRefused` for `~/.l/3f08/x/p`, held by pid 90017 of the live native run (not a stale leftover). Overlapping stage runs collide.
3. **Homebrew missing.** `pkg-config`, Cairo, Pango and DejaVu fonts are not installed (no `/opt/homebrew`). Native C++ builds will need them. Installing Homebrew needs a downloaded installer and sudo, so it is left to the user.
4. **Hostname not set.** `repo fleet hostname apply` needs an interactive sudo prompt (`semio-g1-m02`); left to the user.
5. **Fleet store readers time out** (`fleet`, `workers`, `rates`), so `why-not-ready` could not answer at times.

## Fleet-wide observations (not caused by this machine)
- g1-m19 is `not-in-roster` (needs enrol), g1-m09 `never-enrolled`, g1-m05 `stale-entry`.
- g1-m08 cannot promote its sealed snapshot: a half-written file lacks the export `cargoProfileConfigurationV1`.

## Next steps
- Sample the hung `bun` child during the next native attempt (`sample <pid>`) to find what it waits on.
- User: install Homebrew with pkg-config, cairo, pango and DejaVu fonts, and run `repo fleet hostname apply`.

## Follow-up sampling (attempt started 03:22)
- Process chain: stage runner (bun) → `repo dependencies ensure` (only supervises, sleeps) → bun → sealed-implementation `loader.js` bun child (pid 44830).
- That leaf is CPU-bound, not hung: 46 CPU-minutes after 30 min, memory pressure normal. The sample has no symbols, so the hot function is unknown.
- The earlier failing attempt had the same chain, but its leaf sat idle and was stopped after 600 s without output or CPU.
- Native stage was still running (30+ min) when this note was written; outcome not yet known.
- Open question: what the loader does for 30+ min, and why a later attempt idles. Next: record `sample` output with symbols or a debug trace from the loader.

## Outcome of the 03:22 attempt
- Killed at 03:54 after about 33 min: "no output and no processor time for 600 s". The first-level bun child (pid 44871, 0.13 CPU-s) sat in its event loop (`kevent64`) with no I/O, while its sibling loader (pid 44830) had stopped using CPU. Both waited, so the likely cause is a wait cycle between the two processes (inference, not proven).
- Same signature as the 03:20 kill (pid 90034), so the hang is reproducible on this machine: 2 of 2 sampled attempts.
- Needs a symbolicated trace of both processes' event loops (what each awaits) inside the native stage script `repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/📜️script.ts`.

## Root cause of the native stage kill (supersedes the wait-cycle guess)
- The idle `bun` leaf (e.g. pid 24066, 44871) is only the termination reaper (`🧹️reaper/📜️script.ts <pid>`): it watches the real worker and has no I/O. It is not a deadlock.
- The real worker (loader of the sealed implementation, e.g. pid 23999) burns about 1.5 cores for 30+ min, holds the ledger sqlite files in `.cache/b/l/m/data`, and prints nothing after `dependencies:frontier:111143/111143`.
- The stage runner (`🛰️sidecar/🚦️ready/🟦️.ts:1968`) kills a stage whose only sign of life is processor time after `cpuOnlyStallMilliseconds = 1800000` (30 min; `🌲️process-tree/🧬️schema/🔣️.json:27`). This matches the observed kills at about 32 min. The `kills.log` wording "no output and no processor time" is misleading for this case.
- So the work is legitimate but silent and takes longer than 30 min on this Mac mini (16 GB, 1.5 cores busy), which is why the stage never completes.

## Fix options (not applied: the ready runner is shared by 50+ machines through the live replica)
1. Preferred: make the silent phase report progress (done/total lines or slice reports), so the runner sees movement. Needs finding which function runs after the frontier step.
2. Stopgap: raise `cpuOnlyStallMilliseconds` for the native stage only. Hides the slowness.

## Attempt to place the progress fix (no code changed)
- `repo` logs `last phase started: source.served` (`🏛️sealed/📥️execution/🟦️.ts:33`) and no later phase mark, so the silent work is inside the command the loader runs, not in the loader start.
- The frontier step (`🧾️frontier/🟦️.ts`) already publishes `dependencies:frontier:N/N`; the generation verify loop after it (`🧾️generation/🟦️.ts` ~l.222-262) already calls `advance()`/`control.tick`. So the silent function is not the obvious candidate and a blind progress edit would be a guess.
- Next step needs a CPU profile of the stage: the explicit diagnostic request is the environment variable named by `Protocol.environmentVariable` in `🏗️build/⏱️profile/📊️cpu/🧬️schema/🔣️.json` with `{version,directory}`; run `repo dependencies ensure` once with it while no stage attempt holds the lease.

## Second blocker found: disk space (04:30)
- A profiled `repo dependencies ensure` failed immediately with `APFS host commitment would exceed free space above its reserve`: available 25.06 GB, floor 24.51 GB, requested 4.29 GB, shortfall 521 MB. `df` then showed 23 GiB free of 228 GiB (89% used). The native stage also reports it needs about 24.6 GB free.
- So even when the 30-minute stall rule does not hit, this Mac mini cannot admit the stage: disk, not only the stall rule, blocks it.
- `repo cache gc --dry-run`: nothing collectable (132 KiB). `repo fleet collect g1-m02 --dry-run` got no worker answer in 120 s.
- Space users: `.cache/b` 16 GB, `~/Library/Caches/semio` 14 GB, `~/.cargo` 1.7 GB, `~/.rustup` 1.0 GB; outside the repo: `~/Library/Caches/com.openai.codex` 1.5 GB, `~/Library/Caches/Codex` 1.1 GB, `~/Library/Caches/ms-playwright` 572 MB. Those belong to other apps; not deleted.
- A manual run cannot be profiled while the stage runner holds the host commitment target (collision `HostCommitmentTargetRefused`); the runner restarts attempts at once, so there is no gap.

## Disk cleanup (user: "dev-only machine, decide on your own")
- Removed: `~/Library/Caches/Codex` (1.1 GB), `~/Library/Caches/com.openai.codex` (1.5 GB), `~/.cache/codex-runtimes` (1.2 GB), Codex not running; and the finished-ticket output `26/09/09/PROCEDURAL-3D-END-TO-END/🗑️generated` (250 MB, repo rule: delete generated output).
- Kept: `ms-playwright` (browsers the repo tools may use), the repo CAS (4.8 GB, all referenced, collector says nothing to collect), `.cache/b`, `~/Library/Caches/semio/proc-volume`.
- Free space after: 32 GiB (was 23 GiB at the failure).
