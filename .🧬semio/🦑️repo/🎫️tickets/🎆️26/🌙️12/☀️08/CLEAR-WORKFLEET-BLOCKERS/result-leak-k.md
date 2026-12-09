# Result leak-k (wave 1208a)

## Finding: the published records do not show leaked repo processes

- g1-m04 `memory.json`: the repo-owned memory is 12 `bun-eval` subjects (5076 MB, 4580 CPU s: repo command doors from the sealed implementation loader), the `sh boot.sh run` entry (1058 MB, 4 processes) and the sidecar (547 MB). `systemd --user` (3682 MB, 115 processes) and 407 foreign processes (5.5 GB) are not repo subjects. On this Steam Deck desktop `systemd --user` holds the whole login session, so that figure is mostly the desktop, not repo leaks.
- Swap 8947 MB with 0 MB free and no growth room is the stale state that makes the warden cancel the stage (see result-pin-j.md).
- g1-m08 (macOS): 7 `bun-eval` doors (1929 MB) plus Claude (4.1 GB) and the login window and Finder. The 2 GB admission wait comes from three 3 GB reservations, not from orphans.
- The live dry run (below) proves it: on both workers every repo process tree still has a living owner.

## Change: new collect class `leaked-processes`

Schema-first, routine, signed like the other classes (the request and result envelopes are unchanged).

- `🧺️fleet-collect/🧬️schema/🔣️.json`:
  - the class is added to `Policy.classes`, so it is part of the routine set;
  - `Policy.leakedProcesses` declares the collectable kinds, the reaper pattern, minimum age 15 min, minimum 64 MB, a 5 s grace and at most 64 trees per request;
  - en/de texts `reason.*` and `item.scan-processes`.
- `🧺️fleet-collect/🧹️leaked-processes/🟦️.ts` (new):
  - The scan reuses the host warden's own classification (`classifyWardenSubjectsV1`). A candidate is therefore a process the repo started, never a foreign one. Only the top of each tree is judged.
  - Decision table (`decideLeakedProcessV1`), first row wins: self (the collector and its ancestors), kind not collectable, owner alive, grants unreadable, a live capacity grant covers the tree, creation time unreadable, young, small, then remove as `owner-gone`.
  - "Owner gone" means the parent is init, is missing from the table, or is a reaper (`systemd`, `launchd`, `init`, `tini`, ...).
- `🧺️fleet-collect/🔌️real/🟦️.ts`:
  - `realLeakedProcessPortsV1` reads the process table with the warden's `ps` and locale, reads the grants and the protect file of the host capacity directory, and ends a tree through `terminateOwnedProcessTreeGracefullyV1`. That call is pinned by pid and creation time, SIGTERM first, then SIGKILL, and every signal is noted in the kill journal.
  - The collector is registered in `realFleetCollectorsV1`, so it runs in the worker's own collector role. Windows has no readable table and the class fails there rather than answering zero.
- `⚙️operations/🔣️catalog.json`: the `--what` value list and the description name the class. The generated `🗜️runtime/🔣️.json` and the help fixtures were already stale (they miss `implementation`), so I did not hand-edit them.
- Tests:
  - New file `🧪️tests/🧟️leaked-processes/🟦️.ts`: 9 tests, 4056 expectations.
  - It covers the fixture `🧫️fixtures/leaked-processes.json`, 4000 random facts against the independent Python oracle (extended in `🧪️tests/🐍️.py`), the reaper classification, scans of a synthetic `ps` table, dry run versus real run, a tree that survives its termination, the 64-tree limit, an unreadable table, and a real spawned `sleep` ended by the real port (a wrong creation time signals nothing).
  - The existing suite `🧪️tests/🟦️.ts` still passes (35 tests); its cache-host fixture now lists the new class as refused there.

## Live runs

- Dry run: `SEMIO_LANGUAGE=en repo fleet collect g1-m04 g1-m08 --dry-run`. Both workers already ran the new class (their implementation had advanced), so no worker needed to wait.
  - g1-m04: leaked-processes would free 0 B. Four trees are kept: 3 bun-eval (2.15 GiB) have a living owner, 1 stage (1.85 GiB) is a long-lived kind.
  - g1-m08: would free 0 B. Three trees have a living owner (1.17 GiB) and two are a long-lived kind (487 MiB).
- Real run of the routine classes (same command without `--dry-run`): everything freed 0 B and 0 processes on both workers (g1-m04 in 41 s, g1-m08 in 63 s). The tool answer is the first reading of the new class on those machines.

## Conclusion

No leaked repo process exists on g1-m04 or g1-m08 right now, so the collection freed nothing. The class is in place to catch it when it happens. Its dry run lists each tree it keeps with the reason.

The memory pressure on g1-m04 is the full 8.9 GB swap plus foreign desktop processes. That needs a host-side action (reboot, or restart the user session), which the repo must not take for foreign processes. The m08 wait is genuine concurrent load. Both are capacity, not leaks.

## Not done

I did not look at the sources of the 12 doors on g1-m04 beyond their owner state (alive at the time of the dry run). If they stay alive with growing CPU, they are legitimate fleet jobs, and the lever is the number of concurrent doors admitted on a 16 GB host.
