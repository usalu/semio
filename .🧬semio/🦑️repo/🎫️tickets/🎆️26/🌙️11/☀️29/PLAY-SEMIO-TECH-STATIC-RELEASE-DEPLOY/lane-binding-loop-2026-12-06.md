# Lane binding loop (exit 76), 2026-12-06

## Cause
Two defects, both exposed by the checkout-neutral generation key of Dec 5 22:35.

1. Snapshot lane replaces its node_modules link (the loop trigger).
   `snapshotBindDependenciesV1` (`🏗️build/📸️snapshot/📌️read/🟦️.ts`) runs on every graph read and restart. Its `holds(folder)` kept the lane's link only when it resolved to a generation DIFFERENT from the live checkout's. Generations are now shared, so the lane's link (j/bd2fe...) equals the live one, `holds` is false, and `landBindDependenciesV1` unlinks it and makes a real folder (root-link-watch: 02:21:39, 02:26:39 `<none:Directory>`). The next dependency receipt check sees a non-link: binding-changed, rebind (~300 links), exit 76. Repeat.
2. Generation receipts were not per consumer (latent, would follow after 1).
   Receipt files were `<scopeKey>.<sha>.receipt.json`; a receipt seals the root's stamps, link inodes and source path, so two roots sharing a generation produced different receipts, and `retireJavascriptDependencyGenerationFilesV1` kept only the newest per scope: each root's publication evicted the other's. The evicted root then verified against the peer's receipt (expected target of the peer), the diagnostic seen in the log.

## Fix
- `🧾️generation/💾️storage/🟦️.ts`: receipt name is `<scopeKey>.<consumerId>.<sha>.receipt.json` (consumerId = `dependencyConsumerIdV1(workspace)`); verify reads only its own consumer's receipts; retire keeps the newest receipt of EVERY consumer and removes older ones and any receipt without a consumer id.
- `🏗️build/📸️snapshot/📌️read/🟦️.ts`: `holds` keeps any resolving lane link whatever generation it names; the lane never replaces it. Deviation: a lane with NO node_modules is still bound once at capture as before (needed for workspace closure); only replacement of an existing link was removed.

## Tests (targeted, all pass)
- New `🧾️generation/🧪️tests/👥️consumers/{🟦️.ts,🔣️.json,🐍️.py}`: live checkout and lane sharing one generation, Python oracle for names and survivors, retirement with and without grace.
- `🧾️generation/🧪️tests/🟦️.ts` (glue test extended: foreign-consumer receipt neither matches nor is retired; absent for another root), ingress, scoping, followup, incremental evidence: pass.
- `📸️snapshot/📌️read/🔗️bound-generation/🧪️tests` fixture changed (live-generation link now kept): 3 pass; slice-worker-scope 5 pass.

## Running release
It will NOT pick up the fix: the run pins the tool (`Tool code pinned ... fb52150d48d0`, edits do not reach it) and runs from its snapshot lane. Restarts keep the old code. Stop and rerun the release after it ends (old-format receipts are ignored and retired; no migration). Mitigation without code: none safe while the old tool re-creates the directory each pass.
