# 🧠️ Less memory for the replica daemon: design, 27 December 2026

Nothing built or changed. Follows `daemon-memory.md`; earlier work by others: `replica-memory-rest-2026-12-24.md`, `worker-memory-cuts-2026-12-23.md` and `replica-memory-stage` (24 December, never landed, never compiled). Count: `deletion-census.py`.

## 1. Where the 965,738 deletions come from

| What | Rows | Share | Last one |
|---|---|---|---|
| `.git/objects` | 775,299 | 80.3 % | 26 Dec 11:34 |
| `.cache/f/index` (virtual register of the shared Git stage) | 119,322 | 12.4 % | 20 Dec 22:03 |
| tickets | 43,852 | 4.5 % | today |
| `.bazel-sandbox-*` in the root | 15,164 | 1.6 % | 26 Nov |
| everything else | 9,971 | 1.0 % | today |
| `.git/refs` and others | 2,130 | 0.2 % | 14 Dec |

Renames of trees by emoji changes play no part: only 44 deleted paths live on under the same name with other emoji. `🗑️generated`: 50 rows.

Git objects are still replicated: 11,216 live ones (9.2 GB) and 12,680 of 31,270 journal events of the last 24 hours (41 %), all but one from the hub. That is where the archivist commits (my inference from the origin).

It is built in on purpose: `git_shared` in `🚧️boundary/🛂️policy/🦀️.rs` and README lines 751 ff. share `HEAD`, `refs` and `objects`. The rule in `CLAUDE.md` says "`.git` is never shared". The two contradict each other. Ignore rules cannot stop it: the allow-list is compiled into the binary.

## 2. Steps

**A. Stop sharing `.git`** (allow-list empty; the code already forgets a path that becomes private, without publishing a deletion, and drops incoming events for it).
- Rows: 1,382,365 to about 594,000. With the index register, if that is retired too: about 474,000.
- Memory: about 350 to 450 MB per machine steady (estimate; the 24 December report says about 350 for its subset), more during a save. Journal events: minus 41 %.
- Other machines keep the Git objects they have; nothing is deleted.
- Must be answered first: who on a worker reads Git history or `HEAD`? Known readers: `🌿️git` (stage, guards, linearize, heal), the attestation (`head`, `indexTree`), `packgate`, `consolidate`, `adopt`, `🔬️test-file/🧰️needs`, `🕸️graph/🧾️registry-consistency`. A worker's `HEAD` would stay at its last commit; objects and refs must stop together, or refs point at objects that are missing.

**B. Only forget the spent rows** (`replica-memory-stage`, step 1): at load, drop a deleted Git object that register and manifest both hold as deleted and the queue does not hold. Sharing stays as it is.
- About 350 MB steady. Rows come back during the run and leave at the next start.
- Two of its six replica files no longer match live; needs a rebase, a compile and its three tests.

**C. Tables as on disk**: columns, mapped from a sorted file, with a small overlay for changes.
- After A: about 474,000 to 594,000 rows are left, so it saves perhaps 300 to 450 MB, not the 1 GB I named before.
- What makes it risky: 80 uses of `files` in 18 files and 136 of `manifest` in 23; they take references into the maps, iterate in path order, use ranges and change entries in place. `manifest` decides which version wins; one wrong lookup overwrites newer work or brings deleted files back.
- Mapped file with overlay: would give most of the saving, since clean mapped pages do not count and can be dropped under pressure. Costs: a merge at every save; a new file name per generation (Windows cannot replace a mapped file); a truncated file ends the process (SIGBUS), so the file must be sealed before it is mapped; page faults on a loaded machine in the middle of a loop turn.
- Behind the same interface: only after the maps are private and every use goes through functions (`get`, `range`, `put`, `forget`). That first half changes no behaviour and can be tested alone.

## 3. Recommendation

A, after its question is answered, in the first native build after binary 2. B only if A is refused or takes long: A makes it unnecessary. C not now; decide again with a measurement after A.

| | A |
|---|---|
| Saving | 350 to 450 MB per machine, 41 % fewer journal events |
| Risk | tools on workers that expect a current `HEAD` or history; mixed fleet while some machines run the old binary: they keep publishing, the new ones ignore it |
| Tests | vectors for the allow-list (Rust, TypeScript, Python): nothing below `.git` is shared; load of a state with live and deleted Git rows: rows gone, no deletion queued, no file touched; two replicas, one old, one new: no deletion travels, source files converge as before; `HEAD` readers without shared Git |
| Way back | restore the allow-list; machines then publish and fetch again. Objects made in between exist on the committing machine and at the remote |
| Measure | `footprint` and row count before and after on one machine, 20 samples, one minute apart |

Before the first machine runs it: a copy of `state.ckp`, because the forgotten rows are not in the next one.
