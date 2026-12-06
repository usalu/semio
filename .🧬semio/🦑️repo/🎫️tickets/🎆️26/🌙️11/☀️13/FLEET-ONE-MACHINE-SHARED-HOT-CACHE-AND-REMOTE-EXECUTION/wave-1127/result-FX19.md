ready to land: FX19 (/Users/ueli/semio-wave-sp/1204/FX19/stage, 1 file, queued last, added to solo.txt, precheck prints `FX19 OK`).

Red: the plan tests file `🧰️framework/.../⌨️command/🚏️plan/🧪️tests/🟦️.ts` imported `nxUnitTargetsV1` twice (line 2 and line 31, the latter already importing the whole emit set). Duplicate identifier: tsc fails and the test file does not load, so every land gate fails.

Origin: git log (reading only) shows only the old commit c7d39e7de949; the file is dirty vs HEAD. The line 2 import sits with a 123-line landed block (`public native ${language} Nx emission matches the retained bytes`, lines 330-452) that landed on top of a base which already had the line-31 import. No conflict markers; no other duplicated identifier in the import list (checked all 31 imports); no other debris found in the file.

Fix: delete line 2. Base = live bytes (sha 4b6c260e8895...), tree = live minus line 2. Everything imported at line 31 stays.

Chain: TC1k (in flight at start) was refused at 12:53 (rc=1, 2 gates) and requeued as TC1l, which holds the same path (same stage dir 1203/TC1b/stage, base 13c7b335, one hunk at the Bun child-stream line). It is not touched. FX19 has no `after`: it is meant to land first (solo), and TC1l's one hunk merges cleanly on top because the hunks are disjoint (precheck simulates this and prints OK). No other queued stage holds the path.

Proof (overlay /Users/ueli/.l/3f08/st-FX19-58c49c, live + stage, nice 15, transpiler cache off, pinned python):
- direct bun, `--timeout 120000`: 1 pass, 19 skip (binary/artifact gated), 0 fail, 13 expects.
- tsc: `repo stage typecheck` timed out at 600 s under load (overlay build 30 min, capacity wait 18 min). Targeted `tsc -p` on that single file (config extends the overlay tsconfig, `files` = the file, follows imports): exit with no diagnostics.
- `repo stage chain` is not in the installed repo binary (ST1 not landed), so no chain overlay; with no predecessor and a disjoint TC1l the live-plus-stage overlay is the chain.

Precheck: `FX19 OK`. Pre-existing and not ours: `GT1b ['chain-conflict:...@BS1b']`.
Not done: overlay not deleted (repo-managed warm overlay under ~/.l).
