# 🗂️ Loose areas: every entry of `.cache/f` has an owner

`sh apply.sh` checks, `sh apply.sh --apply` writes. After it, `repo cache gc` covers the folders below.

## What changes

- Ledger policy: 16 tree areas inside `fleet-state`, 1 retirement (`observed`). The 2704 MiB of new limits come out of the `run-records` allowance (6912 → 4208 MiB, holds about 70 MiB today), so the `native` root keeps its cap and no other number or text moves. `reverts-live.py` names two lines, both intended: this cap (`closure-content` was funded from it the same way in `ports/cache-gc/turn14.patch`) and the `CacheCollectV1` type line, which keeps `stamped` recency and gains `unitsOf`.
- `🟦️.ts` of the ledger: an area may have the control folder itself as its directory when it takes named units only (temporaries, probe folders).
- Status (TS runner and Rust `📋️status`): such an area is sized by its units, not by the whole folder.
- `fleet-temporaries` has no authored pattern: `unitsOf` derives it from the register (`cacheTemporaryUnitsV1`, Rust `temporary_units`). Only `<name>[.<pid or hex>].tmp` of an `owner` name matches; `sync` and unknown names stay.
- Rust `🔭️cache-gc-reader`: takes the derived pattern, and reads the process id of a `<host>-<pid>` folder.
- `🗂️fleet-state/`: register of all other entries (`sync` = never removed, `owner` = kept by its writer) with its schema.
- `🧪️tests/🗂️fleet-state/`: law (every name a source can create is declared) and collection cases checked against SQLite.

## Areas (unused = age since last read or write; quiet time 1 h)

| Folder | Writer → reader | Lost if deleted | Unused / limit MiB | Frees now MiB |
|---|---|---|---|---|
| `owner-pool-closures` | script-inputs entries, owner-pool inference → same (by content) | one derivation | 7 d / 512 | 274 |
| `sa` | project-nodes `🟨️.mjs:310` → same (by digest) | re-analysis | 7 d / 256 | 115 |
| `owner-pool-presence` | owner pool → dashboard fleet (valid 10 min) | nothing | 1 d / 16 | 50 |
| `owner-pool-waves` | owner-pool runner → runner | wave derived again | 1 d / 256 | 60 |
| `setup-tmp` | tool setup staging | nothing | 1 d / 256 | 55 |
| `mr` | rates reader → rates reader (by content) | re-read from store | 1 d / 256 | 39 (newer files later) |
| `mv`, `lw`, `gw` | witness copies (views, lag, gaps) | re-read from store | 1 d / 256, 64, 64 | 2 |
| `phase-ledger` | native build → native build | old timings | 3 d / 128 | 36 |
| `closure-graph` | closure-graph save → load (newest) | one walk | 3 d / 256 | 7 |
| `graph-state` | cursor snapshots and verdicts → newest | one tree walk and hash | 14 d / 256 | 1 |
| temporaries of `owner` names in `f` | stopped writers | nothing | 1 h / 64 | 0 |
| `owner-mem-probe-<pid>` | no current writer | nothing | 1 d, process gone / 64 | 59 |
| `remote-execution/blobs` | worker started with `--work-directory` | fetched from the scheduler | 14 d, quiet 1 d, open file / 320 | 231 |
| `remote-execution/work` | the same worker | rebuilt | 14 d, quiet 1 d, live pid or open file / 64 | 0 |
| `observed` (retired) | removed `🌿️git/🔭️observe`; no git call sets it as alternate any more | git recomputes trees | quiet 3 d | 0 now, up to 47 |

Total on 23 Dec: about 0.9 GiB now, up to 47 MiB more after the quiet time of `observed`. Estimate from the age and limit rules applied read-only to the live tree (not a `repo cache gc` run). `closure-content` and `runs` were declared before. `native-build` (output of `native/build.json`, written by the ticket script `26/12/06/.../native-build.sh`, taken by the updater), `lost`, `boot`, `k`, `before-chain-2026-12-23`, `machine.json` and the sync files are declared `sync` and stay. The other retired or probe folders are named by no launchd plist, entry `build.json` or ticket script.

## Not proven

- The Rust changes (`📋️status/🦀️.rs`, `🔭️cache-gc-reader/🦀️.rs`) are not compiled. Apply the whole patch at once: the ledger's `unitsOf` area needs them.
- The Rust reader checks mounts but not open files for guarded areas (as before this patch); it plans, the TypeScript collector checks both.
- A temporary spelled `.<pid>.<name>.tmp` (seen once: `.19227.fleet-status-closure.json.tmp`) is not matched and stays.
- Limits of `owner` entries are their writers' own; they were not checked one by one.
- The law follows literal names (it missed `delete-breaker-confirm.json`, `release.jsonl`, `rounds-held.json` and `replica-summary.json`, now listed as `sync`), listed computed writers and listed schema keys. A name joined to a variable that already holds `.cache/f` is not seen; a new computed writer or literal is.
- `owner-mem-probe-*`: no source or ticket names it; the ledger names the closure store as the writer of the format.
- `native-undeclared.test.ts` of cache-gc has one failing case with and without this patch.

## Tests

Run against live files with the changed ones overlaid (Bun load plugin, repo preloads, write denial on `.cache/f`): new law 4/4; ledger tests (`⚖️law`, `🏠️home`, `📏️needs`, `📐️model`, `🙈️ignored`, `🧾️sizes`, `🔮️sqlite`, `🟦️.ts`, funded lane), cache-gc `🧪️tests/🟦️.ts` and funded status pass.
