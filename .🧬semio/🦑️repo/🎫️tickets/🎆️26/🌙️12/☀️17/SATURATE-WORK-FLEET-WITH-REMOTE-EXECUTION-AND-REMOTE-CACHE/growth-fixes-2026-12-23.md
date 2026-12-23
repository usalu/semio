# 🌱️ Growth fixes: kill records, sidecar PATH, closure content, service logs (2026-12-23)

Three stages under `~/.local/share/semio/`. Nothing was landed, deleted or ended.

## Results first

1. **What stops so many processes: `repo cache gc --reclaim`, started by the hub cache sidecar under disk pressure.** 142,632 of 143,600 records (24 h) come from gc kernels, about 6,930 records (about 2,300 children) per run of 25 to 35 minutes, about one run per hour.
   - The children are short-lived `node` closure-headroom read workers (`capturedNodeMainV1`, `runClosureReadCohortsV1`, `📏️headroom/🧾️closures/📡️session/🟦️.ts`), one per cohort.
   - `close()` of the owned command channel (`🎛️owned-execution/📥️capture/🟦️.ts`) ends stdin and terminates the child at once. Each write of a kill record read the whole folder (143,000 files, 0.3 to 2 s), so the child had usually exited before the group signal: three records per child (group, `refused:send-failed`, process).
   - The rest: sidecar `health` about 340, reaper, cancelled gc runs.
2. **Kill records are bounded** (`growth-kill-records-stage`): at most one prune per 60 s and folder, records older than 24 h and above 20,000 go, at most 2,000 per prune, so the present backlog drains in about an hour of signals. A write no longer reads the folder, and readers open only the files whose name lies in their window. `repo stage test`: 20 pass.
3. **Sidecars follow the installed `repo`** (`growth-sidecar-path-stage`): a `PATH` entry pinning a generation is replaced by `~/.local/bin` (replaced by every install; without it, the generation in `current.json`). Applied by the sidecar entry itself, because the native supervisor still passes the old `PATH`, and by the TypeScript supervisor.
4. **Closure content and service logs** (`growth-closure-logs-stage`): `.cache/f/closure-content` keeps 7 days, 2 GiB, 4,000 records (used records are touched; pruned at most every 10 min, 1,000 files per prune). Relay, compact and cache logs are rotated at 16 MiB (4 MiB tail) by the relay loop and at the start of `compact`, before the compaction that currently crashes.

Effect of bound 2 on the journal: at the present signal rate 20,000 records cover about 3 hours, not 24.

## Checks

| stage | quick check | tests |
|---|---|---|
| `growth-kill-records-stage` | 0 errors | `repo stage test` on the death-note file: 20 pass |
| `growth-sidecar-path-stage` | 0 errors | reexec and retention files: 15 pass (private copy of `🧰️framework`, system bun 1.3.14) |
| `growth-closure-logs-stage` | 0 errors before a last edit of one `.mjs` (not type checked by it); **rerun pending**: a landing has run since 19:56 | rotation and prune tests of resilience: 4 pass (filtered run, same copy) |

Each new rule has fixtures and a Python oracle (`🧫️kill-prune`, `🧫️follow`, `🧫️content`, `🧫️service-logs`).

## Unverified

- The closure-content writer change (`🧭️script-inputs/🟨️.mjs`) is not type checked (plain JavaScript). Its import was checked with bun after a duplicate `statSync` was found and fixed. `🌳️closure-graph/🧪️tests/🧾️content-key` could not run in the private copy (no TypeScript compiler there): run it with `repo stage test` before landing.
- The full resilience test file and the sidecar restart tests did not run.
- The `PATH` fix acts when a sidecar role restarts. Other descendants of the replica daemon keep the old `PATH`. Not measured on a worker.
- The running relay keeps its old code until it restarts; the nightly `compact` rotates anyway.
- The Rust kill-record writer still never prunes; any TypeScript writer on the machine does.
- `rebaseline-fix` holds an older copy of `🔁️replica/⌨️command/🟦️.ts`; landing both needs a rebase of one.

## Follow-up (not done)

Give the channel `close()` a short grace for the child to exit on end of input, or let one headroom worker serve more cohorts: about 2,300 needless `SIGKILL`s per gc run would go.

Before landing `growth-closure-logs-stage`, once no landing runs: `bun "<ticket folder>/offload-saturation-quick-check.ts" ~/.local/share/semio/growth-closure-logs-stage`.
