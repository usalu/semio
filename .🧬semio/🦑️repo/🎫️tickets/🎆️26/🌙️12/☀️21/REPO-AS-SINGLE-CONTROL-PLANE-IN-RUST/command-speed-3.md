# 🏎️ Read-only `repo` commands: measurement, causes, prepared changes (2026-12-22)

Installed generation 25dbcf8c (built 11:57), macOS, 16 GB, load 16-28. Script `measure-command-speed-3.py` (min/median/first output/CPU/memory/profile per command; raw output in `🗑️generated/command-speed-3/`).

## Over 100 ms (median, ms)

| command | time | cause | state |
|---|---:|---|---|
| `file list`, `folder list`, `search`, `query` | > 8000 (cut off) | whole-tree walk | open: tree index (owner a45311d2f8ca712a1) |
| `section list <file>` | > 8000 | graphql `file_by_path` lists every file, `file.sections` parses every source file (confirmed with `sample`) | prepared: point lookups |
| `preflight` | 3000 to > 8000, 9-12 s CPU | four steps read the workspace; laws step reads every manifest and source | open |
| `todo list` | 78000 first, 230-3000 after | stamp comparison of every file on a cold index | patch of round 2 in the tree, not installed |
| `fleet why-not-ready` | 2540 | fleet store budget 2.5 s | open (tree prints the last answer first, still reads in the same run) |
| `tools verify` | 1890 | installed build predates the native probe change | in the tree |
| `blocker list` | 1330-1800 | `Blockers::warnings` replays the event log twice (`folded` and `events`), sha256 per event | open |
| `tree goal` | 1200-1450 | 1070 ms of it `mesh.ensure` in one run; 3.3 MB output | mesh part prepared |
| `claim list` / `claim who` | 1131 / 285 | waits on the NFS claim store (250 ms budget with a local copy) | open: answer from the copy, refresh detached |
| `goal tree` | 550 | whole goal and ticket read | open |
| `fleet status` | 460 | 400 ms reader budget on NFS | in the tree (60 ms plus stored reading) |
| `remote-execution status` | 440 | HTTP observation of the LAN service | open |
| `service host status` | 330 | exit 1 (no service), passes `door.runtime` | not traced further |
| `doctor` | 320 | probes (`capacity` 145, `replica` 100) behind `mesh.ensure` | mesh part prepared |
| `interaction list`, `replica status --local`, `technology list`, `auth status`, `ticket --help`, `land status` | 120-250 | `mesh.ensure` (up to 193 ms) before the command | prepared |
| `capacity status`, `limits <file>` | 200 | host sample interval; fleet memory peaks awaited on NFS | open |
| `leases status` | 140 | not traced |  |
| `graph`, `show projects` | 130-200, exit 1 | fault, see `ports/graph-without-nx/plan.md` | plan |

Everything else answers in 20-100 ms. `ticket --help` and the other domain help pages are not served by the fast help path.

## Cross-cutting causes

1. `mesh.ensure` ran before every command that is not a catalogued native read: loopback connect, read of `mesh.mjs`, and `is_file` of this machine's roster row on the NFS store (1-1070 ms).
2. Point questions answered by listing everything (`RepoContext::files/folders/sections/definitions`).
3. Store reads inside the answer path (claims, limits peaks, why-not-ready).

## Prepared for turn 7 (`ports/command-speed/apply.py`, `--check` fits on 2026-12-22)

- **Mesh:** a command reads only the machine (`ensure_beside`: machine file, stamp, loopback, lock); the look at the store runs in a detached `repo --refresh-mesh-v1`. A ready mesh is stamped, so the store is looked at once per 10 minutes; a mesh that stops answering is looked at on the next command. No verb waits for the store for this. Shared cases `⏱️due.json` with a Python reading (passes); Rust tests count looks and check that the store is never created or opened.
- **Point lookups:** `considers_file/folder` in the codebase walk, `file_at/folder_at/sections_of/definitions_of` on the context; shared case `🗂️codebase/🧪️tests/📍️point-lookup` compares them with the whole walk.
- **Default tool `semio`** (registry row, `--tool` text, help fixtures) and `toolRequirements: {semio: none}` for `graph` and `show`. With it native `inputs` answers without `--tool` (`current_assembly.rs` needs no change), which closes the route of blocker g1-m03-381.

Not compiled and not run in Rust. No timing after the change.

## Budget tests

Structural, per command class: mesh (looks started, store untouched), point lookups (same answer as the walk). Missing: a count of files opened and processes started per command; there is no shared tracer (a4e16 defines one next to the door start-up test).

## Open, in the coordinator's order

- `file list`, `folder list`, `search`, `query` on the tree index, streaming rows (owner a45311d2f8ca712a1).
- `claim list`/`who`, `limits`: answer from the local copy with its age, refresh detached.
- `blocker list` (one replay), `preflight`, `why-not-ready`, `goal tree`.
- Fresh and `--file` graph queries still fall back to TypeScript (graph plan item 5, a571).
- TypeScript reading default follows the registry; `📋️project.json` offers no `semio` choice.

## 🚏️ State for the turns (supersedes the "open" notes above)

Turn 7, in this order, from `ports/command-speed/`: `apply.py`, `apply-local.py`, `apply-reads.py`, `apply-claims.py`, `apply-reading.py`, `apply-tasks.py`.
Turn 19: `apply-index.py`, `apply-search.py` (needs `ignores_in`, `link`, `reread` from `ports/tree-index/`).
`apply-red.py` is applied (red-tests rows 10-13 green: 12/12, 3/3, 4/4, 19/19); it belongs to no turn.
Nothing of the turn patches is compiled or tested; `ad7ab` rehearses their application.
The default tool for execution stays `nx` until producer parity; only reads switch to `semio`.
Left: the dashboard does not yet show unconfirmed claims; the TypeScript claim command does not confirm by itself.
