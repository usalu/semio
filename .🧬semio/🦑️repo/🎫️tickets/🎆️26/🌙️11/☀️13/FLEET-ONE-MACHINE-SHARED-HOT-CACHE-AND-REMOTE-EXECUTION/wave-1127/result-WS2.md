ready to land: /Users/ueli/semio-wave-sp/1203/WS2/stage

# WS2 Workspace graph read keyed by its own input closure (12/03 18:00)
Deutsch: Das Graph-Lesen des Arbeitsbereichs wird nach seiner eigenen Eingabe-Hülle beurteilt: eine Landung außerhalb lässt die Veröffentlichung gültig, eine Landung innerhalb beendet das Lesen als ALT, statt es neu zu starten.

Queued `WS2 ... N1,WS1` (28 files; stacks on N1's observation mjs and WS1's snapshot ts, both with their own bases).

## Mechanism
- The publication gate (`manifestGateV1`, `⚡️caching/🕸️graph/📤️publication`) hashed the whole cut; any change to any cut file made the finished read stale and `freshGraphRestartEnvironmentV1` re-entered the door: a 10-60 min read restarted.
- New member `📸️snapshot/🎯️closure` (schema first, en/de texts): the closure is the set of observation rows the read consumed. Recorded in the observation layer: `record()` (every direct observation, also outside a scope when a closure is active), `retainObservationsV1` (every row a stored, reused or farmed computation hands over, arrays deduplicated by identity), `retainObservedRowsV1`. Each process is a participant: it registers `open` in `SEMIO_READ_CLOSURE` (a directory the digest door creates under `.closure/<lane>`, pruned with the lane), hands over `final` via `finalizeReadClosureV1` (called by the publisher) or at exit, and re-opens when it observes again.
- New `manifestClosureGateV1`: closure `closed` (all participants final, no undeclared, no overflow) and every row judgeable: each row is asked `observationRowFreshV1` (the layer's own semantics: loaded-implementation pins of N1, answer-held closure-graph rows, listings). None changed: `current`, without hashing the 172 k-file cut. Some changed: `keep` with `scope:"closure"`. Anything else widens to exactly the old full-cut answer (`scope:"cut"`, reason en/de: absent, incomplete, overflow, undeclared, unjudged, unreadable). The manifest key is admitted first either way.
- Publisher: an inside change no longer throws: the read is published, kept under its manifest key, `old.json` (what moved) and `next-generation.json` (the queued generation) are written beside it, and en/de notices say OLD and name the coverage ("current for the digest it read, not for the current head"; file-map hashes outside the closure keep the captured values). Policy `insideChange: restart` restores the throw.

## Proof (real-copy mirror of the framework tree, 0 links, nice 10, bun)
- `🎯️closure/🧪️tests` 11/11: verdict table and receipt reading equal hand-derived rows and an independent Python model; recorder (dedupe, contradictory facts both kept, unknown kind undeclared, overflow); participant protocol; gate on a real temp workspace (outside landing current while the cut says keep; inside landing keep; absent/incomplete/undeclared/unjudged widen to the cut; wrong key refused; open participant gets the declared wait); label-old files; en/de texts.
- `👁️observation/🧪️tests/🎯️read-closure` 16/16, the independent oracle for "every consumed input is in the closure": a spy port records its own raw filesystem calls while the real `observedFs` runs; every raw path is a closure row (or a child of a listed row), also by an independent Python coverage; for 7 changes inside (content, vanish, absent appears, name added/removed in a listed directory, stat-ed vanishes, lstat-ed appears) the raw read is re-run to prove it changed and the closure then judges the read changed; 4 changes outside (untouched file, new file in an unlisted directory, content of a merely listed child) leave it current.
- `🎯️closure/🧪️tests/🔒️raw-readers` 1/1: static law (TS scan = Python scan = fixture) of the 76 graph-read modules that import fs read functions directly; a new one fails until reviewed. `🔁️replay` 1/1 (8 hand-derived rows = Python).
- Unchanged and green: manifest tests 7/7, publication stale test 3/3, observation loaded-implementation 11/11, snapshot tests 29/29 + orphans/lane-in-use/notices. `tsc` on the touched files: 0 errors in them (unrelated exactOptionalPropertyTypes noise elsewhere). Mirror and overlays deleted, nothing running.

## Replay on today's real landings (replay-real.ts, `/Users/ueli/semio-wave-sp/1203/WS2/scratch`)
Data: the real closure of the machine's current graph generation (77 103 distinct rows: 29 582 exists, 20 715 lstat, 10 747 analysis, 7 427 file, 4 457 field, 2 335 closure, 1 576 global = 697 closure-graph + 879 generator-contracts, 216 listings) against the 5 301 files changed on 12/03 of which 2 301 are in the snapshot cut. 109 read starts (08:00-17:00 every 5 min), restart wait 90 s, cap 20 restarts:
| read | cut gate (today) | closure, restart on touch (A sound / B upper bound) | closure, finish old (this stage) |
|---|---|---|---|
| 10 min | 19.8 restarts per read, 103/109 starved | 18.4 / 16.4, starved 89 / 70 | 0 restarts, 0 starved, finishes in 10 min |
| 30 min | 19.8, 103/109 starved | 19.8 / 19.7 | 0, 0 starved, 30 min |
| 60 min | 19.8, 103/109 starved | 19.8 / 19.7 | 0, 0 starved, 60 min |
Landings inside the closure: A 1 711 of 2 301 (closure-graph rows widened to every module file), B 944 (judged by answer). Finding: narrowing alone avoids only 7-17 % of restarts, because today's churn is framework code that the closure-graph and closure rows legitimately reach. The saving comes from finishing old instead of restarting; the closure is what makes the label true and what lets landings outside it keep the result current. (`closure` rows could not be expanded offline: the digests are not store file names, so A/B understate inside; the in-process gate judges them exactly through the layer.)

## Not fixed / residual (needs another lane)
- Nx's native file-map hashes every file outside the observation layer: a published `file-map.json` keeps captured hashes for files outside the closure; labelled, not refreshed. A consumer that trusts those hashes as current-head must read the label.
- 76 graph-read modules read `node:fs` directly (store/cache readers or mirrored by rows, not audited line by line); the law test only stops growth. Runtime interception of raw fs is impossible (named imports are not patchable; measured on bun and node).
- Farm children finalize at exit; a child still alive at publication gets 2 s, else the judgement widens to the cut (safe, loses the saving). Next-generation marker is written, a reader that consumes it is not wired (the next read captures a fresh snapshot anyway).
- Snapshot door mode `root` is untouched (it reads a copy, no restarts).
