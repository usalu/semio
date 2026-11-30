ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H300/stage-B then stage-D, stage-F, stage-G, stage-H, stage-K (gate check pending (train); typecheck + tests proven through the fleet gate port, see below). Land order: A, E, C live; B, D, F, G, H, K.
# Result H300: graph chain restaged and proven, stage K (continues H292)
## Restage (coordinator priority)
- G1 left out B (8 typecheck errors) and D/F (stale because B was missing). Live bases of B matched; D..H bases recomputed. Fixes: wiring d.mts (wrap generic per call), reader test stubs (1 argument), wiring tests (manifest possibly undefined), overlay-read test (readFragment row cast).
- Proof: fleet gate port, cumulative stage of B,D,F,G,H,K: typecheck PASSED (g1-m11); tests PASSED at real paths (g1-m15/m11/m07): generations main 37, load 114, owner-records 8, wiring 2, reader 4, publisher 2, verifier loop 3, overlay-read 4, env-pins 6, part-records 5.
- Old 'failed without a named test': proof-overlay paths are unlisted in the file budgets (3072 MB ceiling kills the 300-project test); real paths pass. The overlay recipe artefact (CPython oracle loads ../edge-reads oracle, not copied) is fixed in T/scripts/H300/prove.sh (extra +edge-reads oracle).
## Stage K (K of the list)
- Overlay reads store their complete manifest (content addressed, written by the engine) and return its digest (`overlay`); the environment pin carries it as `head` (kept when a clean read stores none; null on another sealed generation); the next overlay read replaces the sealed manifest by it when its parent/base are the sealed generation and index, frontier, global still exist (engine option `seed`, replaces `indexBase`), so facts, plan, rows and environment all start from the newest records; retirement keeps the head and what it names (liveParts.manifests).
- Test (production path, synthetic engine): edit one owner: derived 1, repeat reads 0, 0; edit another: 1, then 0. env-pins head law 6/6.
## Not done
- I (edgesEnv removal, ~25 files + 140 fixtures) and J (attempt-loop restart): not started; edit list in result-H277.md. Never run: repo land check, a real repo read, the live `repo show projects` measurement (G1/G2 not landed).
Scripts: T/🧰️scripts/H300/ (prove.sh, fgate.sh, make-proof.py, rebases.py in SP/H300).
