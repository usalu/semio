READY: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H209/stage (3 files, bases = live at 04:55; typecheck of the cumulative live+stage proof passed on g1-m07 twice; touched test file 10/10 on g1-m03 via a proof overlay; gate check pending, train)

# Result H209 (11/29 ~04:50): host disk growth, store over its cap

## Numbers
| | before | after |
|---|---|---|
| host free (Data volume) | 79.6 GiB (04:22 81 GiB) | 146.7 GiB |
| host CAS ~/.cache/semio/cas | 68.4 GB used, effective cap 70.3 GB, 97 % | 11.5 GB used, effective cap 89.4 GB, 13 % |
| unit-cache entries held | 12,830 entries, 55-59 GiB | 2,595 entries, 5.6 GiB |
Target (free above 105 GiB, store accepting writes) is met; `repo fleet status --json` cas block: usedBasisPoints 1287, reserve distance 77.9 GB; remote-cache status answers (configured, read-write).

## What grew
| path | bytes | since | owner |
|---|---|---|---|
| ~/.cache/semio/cas (objects) | +10.4 GiB last 1 h, +15.9 GiB 2 h, +21.6 GiB 3 h by object mtime (58.7 GiB total) | ~01:30 | unit-cache root .cache/b/r/m/u (all held) |
| .cache/b/g graph image | 31.5 GiB allocated, 30.8 used of 6 GiB declared; generations/j 19.9 GiB (29k files), members.jsonl 619 MB | created 11/28 01:23, filled over 27 h | graph (journal collector stage about to land; untouched) |
| ~/.sinc/play/.cache/b/r image | 123.5 GiB allocated | stable since 11/26 | play checkout, live 3-day native build + own unit-cache gc (untouched) |
| .cache/b/r image | 18.9 GiB allocated, 9.2 used | | rust, holes returnable by cache gc |
| ~/Library/Caches | 58.6 GiB | all older than the window | not growth, not touched |

## Cause
`UNIT_CACHE_POLICY_V1.gc.staleness.mode` is `dry-run` (test: "shipped in dry-run until the coordinator enables it"). Every 10 min the sweep recorded `retired: 0` (retention.jsonl: 12,826 entries, 2,579 live, stale extern 7,555 + edited 1,389, unreached 1,250). Entries judged dead stayed holders of their CAS objects, so the CAS gc could not evict them (held entries are never evicted), the store filled to the cap that follows host free space, and answered 507.

## Freed, how
1. Coordinator-approved one-off enforce through the product function `retireStaleUnitsV1(root,{mode:"enforce",host})` (script T/🧰️scripts/H209/enforce.ts): scanned 12,830, removed 10,235 keys (stale 7,575 extern + 1,410 edited, unreached 1,250), reclaimed 30,270 CAS objects = 55.0 GB; recent 22 and leased 5 kept.
2. `repo cache cas gc`: 960 entries, 96.9 MiB; 10.7 GiB kept.
3. `repo cache gc --area=graph...`: removed 0 (another collector running; 5.4 GiB to evict per plan). Not forced.
Nothing deleted by hand; play and graph images untouched.

## Eviction below cap (task 3)
CAS gc works (it collects continuously) but treats unit-cache holders as untouchable; no defect in the cap logic. The defect is dry-run retirement with no count/age bound. Not covered by H175/H203 (those bound the remote-cache store). Fix is the stage below.

## Staged: SP/H209/stage (3 files)
- unit-cache schema: staleness.mode "enforce", new bounds maximumKeys 6000 and maximumAgeMilliseconds 7 days, bilingual line (en/de).
- supersession module: pure `boundedUnitsV1` (live entries unused longer than the age bound go first, then the least recently used beyond the count; judge-live only, never grace/undeclared), wired into `retireStaleUnitsV1` (options override the policy; result and retention.jsonl gain `aged`, `surplus`), `unitRetirementLineV1(result,language,at)` typed en/de text (no default language).
- tests: fixture 🧫️fixtures/🔣️.json (5 cases) + python oracle 🐍️.py compared with the TS function; end-to-end dry-run vs enforce with bounds; policy test now expects enforce. Proof: T/🧰️scripts/H209/proof (make-proof.py), 10 pass.
- Not run: the full gate check (train). Untouched: play image, graph image.
- Note: the sweep still runs only when a collector (unit-cache gc watcher) runs retireLocalStaleUnitsV1; after landing, running watchers pick the policy up only on restart (H80 restart scope).

## Open
Graph image 97 % full (generations/j 20 GiB): journal collector stage owns it.
