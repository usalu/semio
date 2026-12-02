# Graph read memory: root cause, fix, measurements, tests

Scope: `repo run semio-hub-bim-component:component` reached 9.5 to 9.9 GB in the slice worker, was cut or restarted, and started the read over (evidence `guest-component5.log`). Read `graph-read-livelock-fix.md` first (round bound, NeverInput, `futileBasisPoints`); this note adds the memory side.

## Root cause (with evidence)

The worker did not blow up at "publishing the admission memo". The log shows the three cuts at:

| line | phase when the worker "grew" | size |
| --- | --- | --- |
| 1657 | attempt 2, "scanning the owners (115758 distinct source observations) (1053 completed owner checks) (173056 verified memo rows)" | 9573 MB |
| 3588 | attempt 4 round 4/5 | 9927 MB |
| 5192 | round 5 | 9849 MB |

In attempt 2 and later every owner is answered from the memo (`observeOwnerFactsMemoizedV1` hit) and only publish/pack touch the whole set. Two defects multiply the row memory in exactly these steps. I measured both on the real sealed memo of the failing scope (`.cache/b/g/m/selected/e4102521…admission.json`, 228 MB: 1086 owner entries, 1,436,043 row references, 318,762 distinct observations; 18 owners hold 1.10 M of the references, 1028 owners hold 0.33 M).

1. `ownerFactsPagesV1` packs the rows of an entry as numbers of the shared row store, and `entry.rows` then calls `packRowListV1.rows()`, which used `store.unpack(id)`: a fresh object, fresh path string and fresh fact text per reference. Two owners naming the same row got two objects. A hit retains the array of the owner in the capture (`retainObservedRowsV1`), so after a restart or a memo seed the worker held one object per reference, 1.44 M live row objects instead of 319 k distinct ones. Measured: 1,436,043 live instances for 1,436,043 references (the same on the 156 MB memo: 881,782 instances where 279,360 are distinct); heap 437 MB to 1822 MB just by holding the row arrays of the owners.
2. `packAdmissionMemoV1` found the memo index of an owner row by the row object (never equal to the rows of the capture, because of 1) and then by `JSON.stringify(row)`: it built the text of all observations (a Map of 319 k texts), the text of every one of the 1.44 M references, and held every fresh row in a strong `byRow` Map. Measured on the 156 MB memo: +650 MB heap and 2 s for the pack alone; on the 228 MB memo it ended with 1822 MB heap and 4.9 GB RSS right after the pack.

The writer was already chunked (1 MB) and bounded; the rest of the RSS (a few GB over the heap) is transient parse/stringify garbage that the allocator keeps: every pass over 1086 owners parsed each page (`JSON.parse`) and stringified it again to write it.

## Fix

- `🧠️memory/🗜️packed-rows`: the store exposes `row(id)` (the existing weak canonical view of the column table); `packRowListV1` hands rows over through it, so two lists that name a row share one object while anyone holds it, and exposes `ids` (the numbers). One object per distinct row, not per reference.
- `🕸️graph/📥️load/📚️owner-facts-pages`: `rowIds(entry)` (the numbers without making a row) and `text(entry)` (the JSON text of the facts, read from the page without parsing it).
- `🕸️graph/📥️load/🧠️admission-memo`: `packAdmissionMemoV1` numbers rows by the row store (`store`, default a private one): an owner with `ids` is indexed through an `Int32Array` (no row object, no text, `rows` never read), an owner with row objects is numbered by `put`; no `JSON.stringify` per reference. `writeAdmissionMemoV1` copies an owner's facts text (`factsText`) as it is instead of parse then stringify (bytes identical to `JSON.stringify(memo)`). A failed or over-limit publish is now said on stderr (`[graph-memo] {"published":false,...}`); before, the `catch` swallowed it and the next worker silently started without a memo.
- `🕸️graph/📥️load/🟦️.ts`: `selectedAdmissionFactsV1.entries` offers `ids` and `factsText`; the publish passes `store:sharedPackedRowStoreV1()`.

No format change: the written memo is byte-identical (228,538,973 bytes before and after on the real scope; committed fixture sha unchanged).

## Measurement (real 228 MB memo of the failing scope, bun 1.4.2, one process: seed 1086 owners, hold every row array like attempt 2, pack, write; script `graph-memory-compare.ts`)

| | old | new |
| --- | --- | --- |
| heap holding the rows of all owners | 1822 MB | 853 MB |
| heap right after pack / pack time | 1822 MB / 1341 ms | 853 MB (no growth) / 576 ms |
| pack allocation | +0.4 GB heap, RSS 4929 MB | none visible, RSS 1916 MB |
| peak RSS of the process (`time -l`) | 6431 MB | 2745 MB |
| written bytes | 228,538,973 | 228,538,973 |

The harness also holds what a publishing worker does not (the memo's 319 k observations as read plus the seeded owners), so the real worker is below these numbers for the publish step; the JS heap peak stays under 1 GB. RSS beyond the heap is allocator slack of the seed (JSON parse of the memo), not of the publish. I could not reproduce the whole worker (taken memo, project nodes, journal); its 2.2 to 3.9 GB live heap from the livelock note is mostly those and unchanged by this fix, but the multiplier on rows (3.4x fewer live rows, no 1.4 M-text pack) is gone, and that was the part that scaled with the owner count.

## Resume after a cut (goal 2)

What survives a cut today, from code and log: the memo is written to a temporary file and renamed (a cut write leaves the previous memo; tested); a restarted worker seeds every owner from the persisted memo (`memo-seed`) and the owner checkpoint (`openOwnerCheckpointV1`), and re-verifies rows (the log shows "seeding owner facts from the memo" at every restart, then 3 to 5 minutes of "scanning the owners (verified memo rows)", not a rediscovery). What was thrown away was therefore not the memo but the worker before it published: the cut hit during attempt 2 (log line 1657) with only the attempt-1 memo on disk. Faster, smaller scan and pack (above) shorten that window; the swallowed publish error (above) is now visible. Two remaining risks, not changed:

- `retireOrphanSelectedAdmissionsV1` (`⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom`) unlinks `selected/<scope>.admission.json` of a scope without `<scope>.json` when headroom is short and no writer holds the scope. A memo of a read in flight (between two workers) is exactly that. Line 86 passes `held` as `async(_scope,body)=>body()`, so it never skips. Only on low disk; worth a grace age.
- The `roundBudget` and the inventory attempt counters are per process, so each restart restarts them (the livelock note's bound applies per worker lifetime).

I did not change the restart protocol itself: the persisted memo is already the resume point, and a faster `memo-check` (exhaustive stale paths, then trust the rest) only pays when many rows are stale; I could not measure it without a live read.

## Planning one target (goal 3)

Already closure-scoped. The registry has 5136 owners; `closeBuildOwnerAdmissionV1` admits only the task and input closure of the selection: 1086 owners for this target (21 %, `selection.kind !== "all"`), file-reached owners ownership-only. Breakdown from the sealed memo of the failing scope: 18 owners carry the targets (1.10 M row references, 77 %), 1028 owners are admitted only for the input group `nativeSources` (the Rust crates the component depends on, 0.33 M references), 40 are ownership-only (900 references). Those 1028 are real dependency-closure members (their sources are part of the cache key of the component), so the set cannot be made smaller without changing what the key covers. Per-owner memory is dominated by the 18 target owners, each reading about 61 k rows of the shared catalogue; after this fix those rows are one object per distinct row.

## Changed files (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`)

- `🧠️memory/🗜️packed-rows/🟨️.mjs`, `🟨️.d.mts`
- `🕸️graph/📥️load/📚️owner-facts-pages/🟦️.ts`
- `🕸️graph/📥️load/🧠️admission-memo/🟦️.ts`
- `🕸️graph/📥️load/🟦️.ts` (entries, publish call, publish failure on stderr)
- Tests: `🕸️graph/📥️load/🧠️admission-memo/🧪️tests/🪶️bounded-publish/{🟦️.ts,🐍️.py}` (new), `…/🧪️tests/🟦️.ts` (the "serialises at most once" law became "never serialises"), and the harness bindings `sharedPackedRowStoreV1:()=>undefined` in `🧪️tests/🕸️graph/{🩹️repair-rounds,🌊️seal-under-churn,🧊️stale-facts}/🟦️.ts` and `🕸️graph/📥️load/🧪️tests/📁️inventory/🟦️.ts` (they evaluate the loader function with a hand-written binding list).
- Ticket scripts: `graph-memory-compare.ts` (old versus new on a real memo; run `bun run graph-memory-compare.ts <memo> old|new`).

## Tests (managed bun directly; `repo test-file` goes through the graph read this note is about)

Pass: bounded-publish 3 (no `JSON.stringify` per reference, no `rows` read, no row object made, no `JSON.parse` of a page while writing, bytes equal the object path, Python `json` reader names the same rows per owner; unretained row appended once and shared instances; restart after a cut reads the persisted memo into a fresh process and republishes the same bytes; a write cut at owner 31 leaves the memo whole and no temporary file); admission-memo 14; packed-rows 6; owner-facts-pages 6; sibling-seed 2; seal-under-churn 4; stale-facts 3; repair-rounds 30 of 32.

Not passing, not caused by this change: `repair-rounds` 2 ("a proven pinned implementation mismatch…", plan-pin root binding of a peer); `📁️inventory` 3 ("memo-hit", "stale-memo", "cancel": identical failures with my loader edits removed, checked with a copy of the loader); `membership-follow`, `candidate`, `records-first`, `reservation`, `parent-budget` fail in the sweep and touch none of the changed modules (not investigated).

## What to look for in the next run

`[graph-memo] {"published":false,…}` (publish failed), the worker RSS at "attempt 2 scanning the owners" (the former 9.5 GB step), and a read that no longer hands over or cuts before its first seal.
