# 💽 Disk reclaim survey (read-only), 28 December 2026

Nothing was deleted or modified. Raw `du` output: `T/🗑️generated/28/disk/`.

## Situation

- `df -h /` at start: 10 GiB available. Re-checked during the survey: **7.4 GiB available** (13 GiB used). Free space is falling because a native build is running right now: `rustc` processes compile `~/.rb/rc-bdc1` (crates `semio_os_*`, `semio_framework_*`, `semio_ui_*`).
- Target: 14 GiB free for the build plus 6 GiB growth, so about 20 GiB free. Still missing: about 13 GiB from the current 7.4 GiB.
- Local Time Machine snapshots: none (`tmutil listlocalsnapshots /` is empty).
- `~/.Trash`: empty. `~/Library/Developer`: does not exist (no simulator data).
- `/private/tmp` and `$TMPDIR`: about 0.7 GiB of session scratch (`/private/tmp/claude-501`), plus about 0.3 GiB of Apple-owned caches under `/var/folders`. Not reclaimed.

## Method and caveats

- Sizes are `du -sk` (allocated), in GiB. Real reclaim can be lower than the sum: APFS clones share blocks, and blocks free only when every clone is removed. I did not establish clone status for each directory (`du -A` gave different numbers for `state/b/d/m`; treat clone status as unknown).
- "Last modified" is the directory mtime. "Recent" means files changed in the last 3 days (or 7 days for `state/b/*/m`).
- "Holders": symlinks found by `find` (`node_modules` links under `~/.rb`), running processes (`ps`), and `lsof +d` on small directories. No `lane.json` files were found. `lsof` on large trees was skipped.

## Table A: remodel-owned or superseded (verify before anything is deleted)

| Rank | Path | Size | Last modified | Who uses it | Regenerable | Owner | Notes |
|---|---|---|---|---|---|---|---|
| 1 | `/Volumes/SemioBuild/cut-state/b` | 19.9 | 2026-12-23 | No symlink into it, no process. Not checked with lsof. | Yes | Unknown (not remodel's brief) | Largest single item in the survey. Contains `birth-12e19d…` 12.2 GiB, `g` 4.0, `p-stranded-…` 1.8, `t` 1.7. Confirm the owner first. |
| 2 | `/Volumes/SemioBuild/state/b/r` | 13.1 | 2026-12-27 (dir mtime) | No `node_modules` link. Dependency generation. | Yes | Unknown (state b generations) | Dir mtime is recent, so confirm nothing is writing here. |
| 3 | `/Volumes/SemioBuild/state/b/p` | 4.5 | 2026-12-17 | No link, no recent files in 7 days. | Yes | Unknown | Not referenced by any found link. |
| 4 | `/Volumes/SemioBuild/state/b/g` | 4.2 | 2026-12-17 | No link, no recent files in 7 days. | Yes | Unknown | As above. |
| 5 | `/Volumes/SemioBuild/state/b/t` | 1.4 | 2026-12-17 | No link, no recent files in 7 days. | Yes | Unknown | As above. |
| 6 | `/Users/ueli/.l/2675` | 6.5 | 2026-12-24 | No holder found. `c` 2.3, `s` 4.2. | Probably | Unknown | Not touched in 3+ days. Confirm the owner. |
| 7 | `~/.rb/pg/.deps/d86890ae77d5bb11851a` | 1.5 | 2026-12-22 | Not linked from any `node_modules`. Active pg generations are `2284918eb79014cc363f`, `b2b112e7b49f312b8e3d`, `e80bd393efa631b033d5`, `262a864388e999ae3481`. | Yes (`bun install`) | Remodel (pg) | 781 entries; no recent file. |
| 8 | `~/.rb/pg/.deps/5f90e628af1956567810` | 1.5 | 2026-12-22 | Not linked. | Yes | Remodel (pg) | As above. |
| 9 | `~/.rb/o/34f9` | 2.3 | 2026-12-26 | Holder dir `c/.holders/96f2f8b5bdf3` last touched 2026-12-26. The live component is `~/.rb/o/9832` (keep). | Yes (component build output) | Remodel | Holder files are empty, so no pid info. Confirm no holder is live. |
| 10 | `~/.rb/blobs` | 2.3 | 2026-12-23 | No holder found. Contains `quality`, `guard`, `tools`, `base`, `inputs`, `pg-backup`. | Partly | Remodel | `blobs/work/quality` 0.33 GiB, `guard` 0.30 GiB, and the rest is `✏️s` and `🧰️framework` copies. |
| 11 | `~/.rb/rm` | 2.3 | 2026-12-24 | No holder found. Contains `✏️s`, `🧰️framework`, `🌎️hub` copies. | Yes | Likely remodel (unconfirmed) | Verify ownership before deleting. |
| 12 | `~/.rb/work` | 0.7 | 2026-12-25 | No holder found. | Probably | Unknown | 48 subdirectories. |
| 13 | `T/🗑️generated` (this ticket): `release-1226` | 0.4 | 2026-12-27 | Ticket output. | Yes | Remodel | Delete per ticket rules, but keep the served candidate. |
| 14 | `T/🗑️generated`: `candidate-1227-native-8fee71-{recovery,opening-progress,ack}`, `candidate-1227-native-8fee71`, `candidate-1227-native-9ab852`, `candidate-1226-design-sources-omitted` | 0.1 each, about 0.6 total | 2026-12-27 | Only `candidate-1227-native-8fee71-transfer-progress` is served (port 51619). Keep it. | Yes | Remodel | Other candidates look superseded. |
| 15 | `~/.rb/quality-rescue`, `~/.rb/good`, `~/.rb/cut-remodel`, `~/.rb/component-0032`, `~/.rb/holds` | 0.1 total | 2025-12 to 2026-12-24 | No holder found. | Yes | Remodel | Small. |

Notes on Table A:
- Items 1 to 5 together come to about 43 GiB. Item 1 alone reaches the 20 GiB target if confirmed superseded, but confirm ownership first.
- Items 7 and 8 (about 3 GiB) and item 9 (2.3 GiB) are the lowest-risk remodel items. They are not linked and have no recent writes.

## Table B: plain regenerable caches

| Rank | Path | Size | Last modified | Who uses it | Regenerable | Owner | Notes |
|---|---|---|---|---|---|---|---|
| 1 | `/Users/ueli/Documents/semio/.cache` (`b` 15.1, `f` 6.6, plus small dirs) | 22.0 | 2026-12-28 | Shared worktree cache, written today. | Yes | Repo (shared) | Lives inside the shared live worktree. Changes replicate to other machines. Coordinate before touching. |
| 2 | `~/.cache/semio` | 6.5 | 2026-12-23 | Not checked. | Yes | Repo | Nothing found holding it. |
| 3 | `~/.cache/codex-runtimes` | 1.2 | 2026-12-26 | Codex tool. | Yes | Other (Codex) | Not ours. |
| 4 | `/Volumes/SemioBuild/state/f` (`closure-content` 0.6, `runs` 0.4) | 1.0 | 2026-12-27 | Repo/fleet state. Recent activity 2026-12-27. | Yes | Repo | Possibly still in use; check before deleting `runs`. |
| 5 | `~/Library/Caches/semio-repo` | 0.95 | not checked | Repo cache. | Yes | Repo | |
| 6 | `~/Library/Caches/semio` | 0.67 | not checked | App cache. | Yes | Repo | |
| 7 | `~/Library/Caches/Codex` | 0.65 | not checked | Codex. | Yes | Other | |
| 8 | `~/Library/Caches/copilot-sdk` | 0.47 | not checked | Copilot. | Yes | Other | |
| 9 | `~/.cargo/registry` | 0.47 | not checked | Cargo downloads. | Yes (re-download) | Shared toolchain | Fine to clear if network is available. |
| 10 | `~/Library/Caches/Google`, `Firefox`, `Steam`, `bun`, `github-copilot-git-2.56.1`, `BraveSoftware`, `DuckDuckGo` | 0.4 to 0.5 each, about 2.0 total | not checked | Browsers, Steam, bun. | Yes | Other | Bun cache is regenerable. |
| 11 | `~/.rustup` stable toolchain | up to 1.3 (both toolchains) | not checked | `nightly-2026-07-20` is active (override in `rust-toolchain.toml`). Stable is unverified. | Yes (re-download) | Shared | Remove stable only if unused. |
| 12 | `/private/tmp/claude-501` | 0.66 | active | Harness session output. | Yes | Harness | Not ours to delete. |
| 13 | `/var/folders/.../T/` (`node-compile-cache` 0.2, `remodel-size-ladder` 0.06, `semio-walk-image-*` about 0.06, `playwright_*` profiles about 0.01) | 0.3 | not checked | Node compile cache; remodel scratch. | Yes | Mixed | The `remodel-size-ladder` and `semio-walk-image-*` entries are remodel's. |

## Table C: other people's work (do not touch)

| Path | Size | Last modified | Why it stays |
|---|---|---|---|
| `/Volumes/SemioBuild/state/b/d` | 14.0 | 2026-12-17 (dir mtime); `m` active | **Active.** `~/.rb/rc-bdc1/node_modules` links into `d/m/j/aea04c32c2f475cb201e/node_modules`. |
| `~/.rb/rc-bdc1` | 2.5 | 2026-12-27 | **Active build.** `rustc` is running on it now. |
| `~/.rb/o/9832` | 2.4 | 2026-12-27 10:40 | **Active.** Holds component `c/8fee71f62341` built from R. |
| `~/.l/3f08` | 10.9 | `s` modified 2026-12-28 00:00 | **Active.** Recent writes; owner not found. |
| `~/.rb/pg/.deps/2284918eb79014cc363f` | 1.7 | 2026-12-22 | **Active.** Linked by `pg/node_modules` and `nest/node_modules`. |
| `~/.rb/pg/.deps/b2b112e7b49f312b8e3d`, `e80bd393efa631b033d5`, `262a864388e999ae3481` | 1.5 each | 2026-12-22 | **Active.** Linked by `pg/✏️s`, `pg/🎓️teaching`, `pg/🌎️hub`. |
| `~/.rb/pg` (rest: `🎓️teaching` 3.2, `✏️s` 1.4, `🧰️framework` 0.9) | 15.6 total | 2025-12-25 | Active, linked into remodel and nest trees. |
| `~/.rb/nest` | 6.2 | 2026-12-24 | Nest plugin's tree, including `.deps` 0.3. |
| `/Volumes/SemioBuild/cut-state` (outer dir) | 20.4 | 2026-12-23 | Covered in Table A. |

## Recommendation

1. Smallest safe step (about 5 GiB, no owner conflicts): delete the superseded `T/🗑️generated` candidates, keeping `candidate-1227-native-8fee71-transfer-progress`. Then remove `pg/.deps/d86890…` and `5f90e6…` after confirming with the pg owner. Those are about 3 GiB, plus `~/Library/Caches` regenerables.
2. Reaching 20 GiB: after the owners confirm, `/Volumes/SemioBuild/cut-state/b` (19.9 GiB, Table A item 1) is the single largest candidate. Alternatively `state/b/{r,p,g,t}` (23 GiB together), if none of them is in use.
3. Do not start deletion while `rc-bdc1` is compiling. The build is consuming space now, and deleting its inputs could break it.

Unverified: clone status of every item; the owner of `cut-state`, `state/b/{r,p,g,t}`, `~/.l/2675`, `~/.rb/rm`, `~/.rb/work`; whether `~/.rustup` stable is used; `lsof` holders on large trees.
