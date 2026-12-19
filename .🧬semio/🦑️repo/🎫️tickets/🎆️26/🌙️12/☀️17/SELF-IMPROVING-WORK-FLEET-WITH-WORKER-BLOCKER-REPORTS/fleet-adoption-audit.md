# 🧭 Fleet Adoption Audit (g1-m01 … g1-m21)

Read-only audit. Snapshot taken 2026-12-18 about 06:06 UTC (epoch ms 1797574008000). Only this file was written.

Sources: `SEMIO_LANGUAGE=en repo fleet why-not-ready`, `SEMIO_LANGUAGE=en repo blocker list`, `/Users/Shared/semio-store/v1/origins/<origin>/{ready,sidecar-code,converge,activity,retired,head}.json`, `…/🚧️blockers/<origin>.jsonl`, and this machine's `~/.local/share/semio/repo/current.json`.

Local repo generation: `516bbe882e7e…` (mode `release`, source `.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo/repo`).

## 1. Per-worker table

Columns: readiness (why-not-ready), native repo binary (ready digest, sidecar `current`), automatic blocker reports (blocker jsonl), replica freshness (`activity.json` ages in minutes).

| Worker | 1. Readiness | 2. Native repo binary (ready digest / sidecar current) | 3. Blocker jsonl (lines, last `data.at` ms, agents) | 4. Replica age min (progress / wall) |
|---|---|---|---|---|
| g1-m01 | Unverified: readiness record expired | `9e14a7472fed` / False | none | 1.4 / 0.0 |
| g1-m02 | Working: dependencies 3/6 (inputs changed) | `9dc2da9f2c2f` / False | 82, 1797563931932, fleet-readiness | 165.9 / 165.0 |
| g1-m03 | Refused: launcher check (supervisor-code-stale) | `fbfa48f5a38b` / False | 7, 1797572117365, fleet-readiness | 0.3 / 0.3 |
| g1-m04 | Refused: disk-unfit (needs 6144 MB, 1939 MB free) | `6a40dbc9881b` / True | none | NA (no progress fields) |
| g1-m05 | Retired (operator only) | `329d989890b6` / False | none | NA (retired) |
| g1-m06 | Backoff: loop-failed (TypeError in Texts schema, try 4) | `000000000000` / False | none | 0.0 / 0.0 |
| g1-m07 | Working: dependencies 3/6 (lock out of date) | `7adc4e5314c7` / False | 78, 1797574001072, fleet-readiness | 0.9 / 0.9 |
| g1-m08 | Refused: memory-low (3318 MB vs 7044 MB floor) | `a0a994b79775` / False | 52, 1797564064574, fleet-readiness | 0.9 / 0.9 |
| g1-m09 | No readiness record ever published | none published / n/a | none | NA (no activity) |
| g1-m10 | Working: native 1/6 (@iarna/toml unresolved) | `ad393bf51f86` / False | none | 0.0 / 0.0 |
| g1-m11 | Working: native 1/6 (lock out of date) | `251b1cfac1db` / False | 61, 1797572600353, fleet-readiness | 0.3 / 0.3 |
| g1-m12 | Working: native 1/6 (lock out of date) | `1459743f7c82` / False | 26, 1797573083246, fleet-readiness | 0.0 / 0.0 |
| g1-m13 | Working: dependencies 3/6 (@iarna/toml unresolved) | `b0cde97b3550` / False | none | 0.1 / 0.0 |
| g1-m14 | Refused: replica-catching-up (2891 events) | `98acf8a36603` / False | 5, 1797572281841, fleet-readiness | 0.6 / 0.6 |
| g1-m15 | Working: repo-mcp 2/6 (native compile fallback failed, exit 101) | `14894119e4f5` / False | 28, 1797573800376, fleet-readiness | 7.2 / 0.0 |
| g1-m16 | Working: dependencies 3/6 (lock out of date) | `503a9a24f82a` / False | 37, 1797572664337, fleet-readiness | 0.4 / 0.4 |
| g1-m17 | Working: dependencies 3/6 (ambiguous native storage) | `b4bfe26e8c86` / False | none | 5.7 / 0.0 |
| g1-m18 | Working: native 1/6 (lock out of date) | `80ea0106dcce` / False | 110, 1797573940520, fleet-readiness | 1.1 / 0.9 |
| g1-m19 | Retired (operator only); repo-mcp compile error | `c3ebd940805c` / False | none | NA (retired) |
| g1-m20 | Working: dependencies 3/6 (@iarna/toml unresolved) | `fac037c0baaa` / False | 2, 1797558106923, fleet-readiness | 0.2 / 0.2 |
| g1-m21 | No usable fleet credential, not registered | none / n/a | none | NA (no store records) |

### Native repo binary: findings

- No worker reports the local generation `516bbe882e7e`. Its only substring hit in the store is an unrelated field in `g1-m15/memory.json`. The sidecar `roles.*.running` hashes are per-role 12-char values and do not match the generation, so the repo binary generation cannot be confirmed for any worker from these files.
- Only g1-m04 has top-level sidecar `current=True`. The others are False, mostly because one or more roles (usually `health`, sometimes `agent`/`graph`/`ready`) are stale. The role snapshots change every few seconds, so per-role counts are noisy and not reported here.
- `ready.json.digest` is the source digest per worker. Every worker has a different digest, and none matches a local one because no local digest is recorded.

### Blocker reports: findings

- 11 workers have `…/🚧️blockers/<origin>.jsonl`. Every line has `data.agent = fleet-readiness` (automatic), so workers do not author their own reports. The exception is g1-server, which has 209 lines from agent `e6ed01c9-56aa-41e5-9970-1b819fc32940`.
- Last events are old for g1-m02 (about 168 min), g1-m20 (about 265 min) and g1-m08 (about 166 min). The rest are within about 60 min of the snapshot.
- m01, m04, m05, m06, m09, m10, m13, m17, m19, m21 have no file.

### Replica freshness: findings

- g1-m02 (166 min) and g1-m04 (no progress fields) are the most stale. g1-m15 (7.2 min progress age) and g1-m17 (5.7 min) are next.
- `activity.json` lacks `progressMs`/`wallMs` for g1-m04, g1-m05, g1-m09, g1-m19 and g1-m21.

## 2. Retired, never enrolled, not in roster (need operator)

- **g1-m05**: retired (`retired.json` `retired:true`, by g1-m12, probation for a stale-base write). Only the operator lifts this.
- **g1-m19**: retired (`retired:true`, by g1-server, stale-base-write). Only the operator lifts this. Its last readiness stage is repo-mcp with a compile error.
- **g1-m09**: holds `fleet-auth.json` (enrolled key) but has published no readiness record and no activity. Operator should check why it is silent.
- **g1-m21**: no fleet registration, so no usable credential. Its store only has `conflicts.json` with one loser conflict. Operator must enrol it or drop it from the roster.
- **g1-m06**: not retired, but its readiness loop fails on a schema bug (`schema.definitions.Texts.const[language][code]`). Fix before operator action.

## 3. Top 5 open blockers (`SEMIO_LANGUAGE=en repo blocker list`)

The list shows a SEEN count and an ORIG count. I read ORIG as the number of origins. The summary is truncated by the tool.

| # | ID | Occurrences (seen) | Origins | Summary |
|---|---|---|---|---|
| 1 | g1-m18-94 | 33x | 5 | The lock file of dependency scope . is out of date: Bun would refuse its frozen installation |
| 2 | g1-m16-28 | 22x | 6 | The lock file of dependency scope . is out of date: Bun would refuse its frozen installation |
| 3 | g1-m11-45 | 26x | 4 | Case-sensitive host filesystem required for a directory partition |
| 4 | g1-m18-85 | 5x | 3 | This process (repository:build) made no progress for 18 min and its child process(es) |
| 5 | g1-m08-31 | 12x | 1 | The published leases partition is missing its directory backing |

Blocker 1 is also the shared root cause of the `frozen installation` failures on g1-m07, m11, m12, m15, m16 and m18. The top 5 are not the full set (the list has 60+ open and accepted blockers).

## 4. Notes

- The `why-not-ready` output names the same frozen-lock and `@iarna/toml` resolution faults across at least 9 workers. Those are the main fleet blockers.
- No file was modified except this report. Nothing was filed or confirmed in the blocker store.
