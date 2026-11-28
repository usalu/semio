# Plan H166: move mutation leaf bundles from flat names to the taxonomy directory layout (NOT started)

Source: result-H157 (`mutation-leaf-case-table`), survey `T/🧰️scripts/H166/survey-tables.py` (copy of H157's; reads a table list, default `/tmp/h157-tables.txt`; pass the list as argv or regenerate it with `git ls-files '*🧬️schema/🧬️mutations/*/🧪️tests/🔣️.cases.json'`).

## 1. What is red and why
`🗂️mutation-leaf-case-table` checks that every leaf `🧬️schema/🧬️mutations/<owner>/🧪️tests/🔣️.cases.json` lists exactly the bundle directories under `<artifact>/🧪️tests/🧫️fixtures/🧬️mutations/<owner>/`, and that each bundle holds the four facet directories `📸️snapshot`, `🦠️mutation`, `🔺️diff`, `🎯️outcome` (the taxonomy layout). 23 tables are red: 22 norm leaves (din18599, en1997, en1992, vdi3805, iso16757, en1994, en1999) plus 5d. The bundles on disk are flat: `<owner>/<bundle>/🔣️.before.json`, `🔣️.mutation.json`, `🔣️.after.json`, `🔣️.diff.json`, `🔣️.outcome.json`.

Moving only the 23 red leaves would leave a mixed layout and break the shared oracle (below). The consistent move is every bundle of the 15 norm artifacts plus 5d: about 3,019 bundles / about 15k files.

## 2. Mapping (per bundle directory `B`, bytes unchanged, `git mv`-equivalent rename only)
| flat file | taxonomy path |
|---|---|
| `B/🔣️.before.json` | `B/📸️snapshot/⬅️before/🔣️.json` |
| `B/🔣️.after.json` | `B/📸️snapshot/➡️after/🔣️.json` |
| `B/🔣️.mutation.json` | `B/🦠️mutation/🔣️.json` |
| `B/🔣️.diff.json` | `B/🔺️diff/🔣️.json` |
| `B/🔣️.outcome.json` | `B/🎯️outcome/🔣️.json` |
| absent diff (some `🟰noop`/rejected bundles have none) | `B/🔺️diff/🚫️.absent` (empty marker) |
Facet directories must exist in every bundle (the survey's `FACETS` check). Extras to settle in the same changeset: din18599 `update-climate` has a stray `🧾️wire-witness` bundle with only a mutation file (add the three missing facets or drop the bundle and its table row); en1992 `change-member-order` has a `🟰noop` bundle not listed in its table (list it).

## 3. Consumers (all text, rewritten in the same changeset)
1. Shared oracle `✏️s/🔌️plugins/📕️norm/🔮️oracles/🏃️execution/🐍️.py` lines 210-213 (`vector()`), used by all 15 norm artifacts: replace the five `"%s/🔣️.<facet>.json" % stem` reads by the five taxonomy paths of the mapping.
2. Every `mutate-*/🥒️.feature` template `<dir>/<fixture>/🔣️.before.json` (and `.after/.mutation/.diff/.outcome`).
3. Every `mutate-*/🦀️.rs`: hundreds of `include_str!("…/🔣️.before.json")` (and the other four) with relative `..` chains that gain two segments for before/after (`📸️snapshot/⬅️before/`) and one for the others.
4. Remaining text consumers (about 60 files by H157's survey, counted again by the codemod dry run): norm and 5d `🧪️tests` harnesses (`🟦️.ts`, `🐍️.py`), README tables, generator inputs listing the old flat names, the taxonomy fixture rows that name the flat files, and the Nx/Bazel input globs that mention `🔣️.before.json`.
Measured by H166 (text scan of `✏️s`, `🧰️framework`, `🌎️hub`, fixtures and generated dirs excluded): 72 consumer files = 39 `🥒️.feature`, 23 `🦀️.rs` (incl. `✏️s/🧪️tests/🧪️mutation-vectors/🦀️.rs`), 5 `🟦️.ts` (incl. `✏️s/🔌️plugins/📕️norm/🧪️tests/🔗️demo-referential-integrity/🟦️.ts`), 4 `🐍️.py` (incl. the shared oracle), 1 `.json`. The codemod dry run must reproduce this list exactly (refuse otherwise).

## 4. Fail-closed codemod design (one script, `T/🧰️scripts/<lane>/move-leaves.py`)
- Explicit roots only: `--artifacts <abs dir>...` and `--consumers <abs file list>`; no default, no cwd. Resolve each root, refuse a root that is not inside the checkout, is a symlink, or whose realpath differs.
- Refuse an empty scope: abort before any write if zero bundles or zero consumers are found, or if the bundle count differs from the survey count (3,019 +- 0) unless `--expect N` says otherwise.
- Phase 1 (read-only plan): build the full list of renames `(src, dst)`; abort on any dst that exists, any bundle with a facet file missing/extra (unknown name), any src outside a `🧬️mutations/<owner>/<bundle>/` shape, or any path over 256 characters (CLAUDE.md limit). Write the plan as JSONL under `🗑️generated/`.
- Phase 2 (consumers): span-keyed edits, never name-keyed: for each consumer, find the literal occurrences of the five flat names with their byte spans, require each occurrence to sit inside a recognised context (a `include_str!(...)` argument, a `"%s/…" % stem` format, a feature template cell, a markdown table cell); an unrecognised occurrence aborts with file:line. Apply all spans of one file in one pass from the end to the start, re-reading the file first (replica daemon, peers edit).
- Diffstat check: after phase 2 the sum of removed and added occurrences per consumer must equal the planned span count; total renames must equal planned renames; `git diff --stat` (read-only) must show only renames and the consumer files; abort and restore nothing (the script writes only after the full plan validates; on any mismatch it stops before phase 3).
- Phase 3 (renames) runs last, with `os.rename` only (no copy), directory by directory, idempotent: a bundle already in the new layout is skipped only if all five dst exist and no src remains.
- Post-check (still in the script): re-run the survey (`FACETS` + table-vs-bundle) over all tables; must report zero RED and zero flat bundles.

## 5. Proof (before landing)
1. Survey: all 15 norm artifacts and 5d report `ok` (no RED, `flat=[]`).
2. Shared Python oracle end to end on one norm artifact (suggested: `🏛️en1992`, 13 vectors per table): run the artifact's oracle runner (`🐍️.py` entry, through `repo` on an idle worker, parallelism 1-2 slot) before and after on a scratch copy of that artifact under the ticket folder; the five vector files read per row must be byte-identical (compare sha256 of each (before, mutation, after, diff, outcome) tuple before vs after), and the oracle's accepted/rejected verdict per row identical.
3. `repo test-file` on the red `mutation-leaf-case-table` test (green) and one `🥒️.feature` of the same artifact.
4. `repo cargo check -p <artifact model crate> --tests` for the artifacts whose `mutate-*/🦀️.rs` changed (`include_str!` paths are compile-time: a wrong path is a hard error), at least en1992 and 5d, then the rest on workers after landing.

## 6. Why one changeset in a quiet window
- The flat names are read by the shared oracle and by every artifact, so any state with some artifacts moved and the oracle not yet changed (or the reverse) is red everywhere; the oracle cannot support both layouts (greenfield rule: no compat layer).
- 15k renames plus about 60 consumers touch the shared replicated worktree; the replica daemon copies each change to 50+ machines within about a second and peers write the same artifacts (norm artifacts are under active edit: en1996, din4108, din16798 schemas changed in the last days). Concurrent last-writer-wins on a consumer between phase 2 and phase 3 would reintroduce flat names.
- Therefore: announce a freeze of `✏️s/🔌️plugins/📕️norm` and 5d in coordination.md, run phases 1-3 back to back in one invocation (minutes), run the post-check, land through the single train changeset (renames and consumer edits together; the land overlay must see both or neither), and release the freeze only after the proof of section 5 step 3-4 ran on workers.
- Rollback is the plan JSONL inverted (dst to src) plus the consumer spans inverted; keep both in `🗑️generated/` until the train is green.
