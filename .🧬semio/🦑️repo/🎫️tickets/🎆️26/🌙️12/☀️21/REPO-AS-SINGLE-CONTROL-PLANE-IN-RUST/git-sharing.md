# 🌿️ What the fleet shares of `.git` (read-only findings, 2026-12-22)

W = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree`. This Mac is **g1-m03** (`.cache/f/machine.json`).

## Conflict with the project rule

`AGENTS.md` (`CLAUDE.md` is a link to it): "There are no branches, pull requests or merges, `.git` is never shared and no git hooks are installed." The implementation shares part of `.git`, on purpose.

## What is shared

- `HEAD`, `packed-refs`, everything below `refs/` (except `refs/codex`, `refs/copilot`), everything below `objects/` (except `tmp_*`, `objects/info/alternates`, `*.lock`). Code: `git_shared` in `W/🚧️boundary/🛂️policy/🦀️.rs`, `GitPolicy` in `W/🚧️boundary/🧬️schema/🔣️.json`. The pack gate narrows `objects/pack` and keeps `objects/info` local.
- Not shared: index, config, `logs/` (reflog), hooks, info, `FETCH_HEAD`, `ORIG_HEAD`, operation files.
- The index travels indirectly: the archivist's stage is a register set under `.cache/f/index*`; every member rebuilds its `.git/index` to it.

## Since when, and by which decision

- Ticket `SHARED-WORKTREE-FLEET-OVER-NFS` (2026-11-09), `design-contract.md`, sections "Boundary" and "Git": "a commit on one worker is the same commit on every worker".
- `1113-git-state-contract.md` (2026-11-13) narrowed it after faults (index, reflog, config, IDE files had been shared) and made the allow-list above.
- The private-refs exception is documented in the schema; `git log -S` first finds it in the archivist commits 2dab52f8517 (12-09) and 31ba7e90684 (12-12).
- Operator runbook `W/README.md`, "Git state" and step 7 "Archivist".
- I found no recorded decision by a person that lifts the `AGENTS.md` sentence.

## What a receiver does

- Writes the file (atomic replace). Git is not involved, so **no reflog entry** is made.
- Ref files and `HEAD` are last writer wins by hlc. A foreign value **moves the local branch**, including the checked-out one; a foreign `HEAD` switches or detaches the checkout without touching the worktree; `packed-refs` is replaced whole.
- The index is rebuilt to the archivist's stage; the old one is kept under `.cache/f/lost/index-*` (two such files here).
- Concurrent commits: the runbook promises that the losing machine re-creates its commits on top ("linearise"). This exists in the TypeScript replica only. The Rust module `W/🌿️git/🔱️linearize` has **no caller**, so with the Rust daemon the later ref wins and the other commit is unreferenced (the design contract says that for the version before linearisation). Without a reflog it is found only by its id, until git prunes it.
- Not tested: whether an unpublished local ref value is kept in `.cache/f/lost` before it is replaced. No ref copy is there on this Mac.

## Did this Mac apply foreign refs? Yes

171 ref paths have journal events. 117 local files hold a value that another origin published first (g1-m01, g1-m04, g1-m16, g1-m19, g1-server), 116 of them written after that event.

| ref | from | journal | file written | newest reflog entry |
|---|---|---|---|---|
| `refs/heads/🐙ueli/⛳wip` (**checked out here**) | g1-server | 12-22 03:06:18 | 03:06:32 | 11-13, names another commit |
| `refs/remotes/origin/🐙ueli/⛳wip` | g1-server | 12-22 03:07:58 | 03:08:00 | 11-12, names another commit |
| `refs/remotes/origin/HEAD` | g1-m01 | 12-13 19:50 | 12-20 06:28 | 12-19, names another commit |
| `refs/old-repo/g1-server/**` | g1-m04 | 12-20 06:16 | 12-20 06:28 | none |

So the branch of this checkout was moved by the fleet without a trace in the reflog.

## If `.git` were no longer shared

- Archivist commits would not arrive: every other machine keeps its old `HEAD`, `git status` shows all synced changes as local modifications.
- The stage registers would name objects that never arrive (`objects-missing`, the index stops following).
- The history gate ("never publish an old committed version") reads the local line; it would not know newer commits and protect less. Merge bases from commits age the same way.
- Bootstrap archives and the `git-broken` repair assume the shared files.

## Smallest clean alternatives

1. **Strictly rule-conform (recommended):** nothing inside `.git` is shared. The store holds a bare repository; the archivist pushes to it; each daemon fetches into `refs/remotes/fleet/*` and advances the local branch only by fast-forward with compare-and-swap (`git update-ref -m … <new> <old>`), which writes a reflog; otherwise it reports and leaves the branch. Stage registers and history gate keep working. Cost: git transport and a second copy of the objects in the store.
2. **Smallest change:** share only `objects/` and one ref namespace written by the archivist alone (`refs/semio/<group>/*`); `HEAD`, `packed-refs`, all other refs stay private; the same fast-forward step as above. Less code, but still writes below `.git`, so `AGENTS.md` would have to say so.

Either way the unused linearisation can go: only the archivist commits.

## Open

- Which other machines applied which refs: not checked.
- Whether sync was on here at 03:06: not checked; the file time shows the value was applied then.

## Decision (coordinator, 2026-12-22): nothing under `.git` is shared

### How the archivist's commits reach the others

An ordinary fetch from the existing remote `origin`. The checked-out branch tracks `origin`, and g1-server publishes the remote-tracking ref right after its commits, which fits a push (GitHub itself was not asked). No new service, nothing changes on another machine.

- A person, or later a `repo` command: `git fetch origin`, then `git reset --mixed origin/<branch>` if `git merge-base --is-ancestor HEAD origin/<branch>` holds. Files are already there; only the branch and the index move, with a reflog entry, by this machine's own action.
- The daemon does not do it: it never moves a ref or the index.
- Until then `status` should say how far `HEAD` is behind `origin/<branch>` (no network, reads local refs).

This replaces alternatives 1 and 2 above.

### What has to go or change

Boundary (nothing under `.git`), the stage registers (`.cache/f/index*`, `🌿️git/📮️stage`), linearisation, pack gate and consolidator, the fleet comparison of `HEAD`/stage/view, the `git-broken` repair that restores from the fleet, bootstrap archive and adopt paths for `.git`, the runbook section "Git state". The history gate and merge bases stay, on local refs: between a commit on the archivist and the fetch here they are older, so a returning old version is judged by the replica register alone for that span.
