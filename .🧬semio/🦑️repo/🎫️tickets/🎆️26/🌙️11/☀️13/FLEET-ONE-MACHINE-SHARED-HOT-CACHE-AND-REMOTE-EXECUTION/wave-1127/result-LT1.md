ready to land: /Users/ueli/semio-wave-sp/1204/LT1/stage (train checks; queued `LT1 <stage> LP1b` after RP1b)

# LT1: new-file bases that already exist live

Root cause: `landBaseProblemsV1` reports kind `exists` for any staged new file (base null) that has a live file, whatever its bytes; `landSettleBasesV1` only rebased kind `stale`.

Fix (land/🟦️.ts, land/🧭️flow/🟦️.ts, land/📖️texts/🔣️.json), used by `repo land` and `land batch` through `landSettleBasesV1`:
- `landPresentV1`: an `exists` entry whose live (or held predecessor output) hash equals the staged `after` is dropped from the changeset: neither applied nor refused; reported "already on the live tree" / "bereits im Live-Baum" (key `base.present`). Applies with or without `--rebase`.
- `landRebaseV1`: with `--rebase`, an `exists` entry of a stage that names predecessors (`after` non-empty) is merged three-way against an EMPTY base (same `git merge-file` path as stale bases). Clean: live hash becomes the base. Conflict: refused, and `rebase.hunk` names the first conflicting hunk (start line, staged/live line counts, hunk count) in en and de (`landHunkV1`).
- Limits: with an empty base two different non-empty files conflict, as git merges them (clean only when one side is empty). A different-bytes entry of a batch predecessor still held (not yet on live) stays refused: only its hash is known.

Tests (land/🧪️tests/🟦️.ts): law test over `🔣️new-file-bases.json` (7 cases: identical, different-clean, different-conflict x2, no chain, no rebase), oracle `🐍️new-file-bases.py` (Python model, uses `git merge-file` as third-party); both must equal the fixture, in en and de; plus an end-to-end land of a stage with an identical live new file.

Proven (one overlay `~/.l/3f08/boot-LT1`, nice 15, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, deleted afterwards): land test file 76 pass / 0 fail with --timeout 90000 (at default 5 s two unrelated heavy tests timed out under load ~50). Stage-restricted tsc over land/🟦️.ts, flow, tests with a hand-made tsconfig: 0 errors in land files (26 errors in unrelated files from the simplified config). Not run: `repo land check`, other suites. Stage files: land/🟦️.ts, 🧭️flow/🟦️.ts, 📖️texts/🔣️.json, 🧪️tests/🟦️.ts + 2 new fixtures. Peers RG1 (texts) and TY2 (flow) also touch these files: the train rebases three-way.
