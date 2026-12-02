ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H363/stage — gate check pending (train); bases = live at 08:25 (11/30); no stage order needed; land with --rebase after H341/H347/H355-stage-3 (same gates/remote/command files, hunks disjoint).

# H363: baseline-aware tests gate for `repo land`

## Problem
The tests gate refused any stage whose overlay run had a red test, even when the same test fails identically on the live tree. Every live red blocked every unrelated landing until fixed.

## Design (schema first)
- New member `land/📒️baseline`: schema (Policy, Row, Verdicts, Red, Ledger, Case, bilingual Texts), module, tests (language-agnostic table + Python oracle + gate scenarios).
- Rule per red test file of the overlay (pure, `landBaselineClassifyV1`): touched by the stage (it writes/deletes the file or any path in its folder: fixtures, oracles) -> refused, live never asked; no live verdict -> refused (fail closed); file green on live -> refused (stage-caused); red on live: every failing test name also fails on live (or crash on both) -> WARNING only; new names beside live-red ones -> refused for the new names only.
- Live verdict per file = `repo` verdict-reuse key of the file ON THE LIVE CHECKOUT (file, import closure, member folder, toolchain, envelope) => "live tree fingerprint + test content hash", computed once per live revision of those inputs; passed rows live 24 h, failed rows 30 min (a flake never excuses for long). No verdict cache existed in use (verdict-reuse is only a library), so it is reused as the key.
- Computed: one fleet worker run through the land remote port with an EMPTY delta (plain checkout test of the live replica; gate port now omits the overlay when there are no entries, the offload schema refuses empty overlays), else locally on the live tree via the same `landTestFilesV1`. A run that names nothing / not verified / expired / throws is `unknown` and never cached.
- Ledger of live reds: `.cache/f/land-baseline/live-reds.json` (machine state via machinePathV1; schema Ledger: file, key, names, since, checkedAt), rewritten with the verdicts; a red drops out when the file's live key changes or it turns green. Verdicts: `live-verdicts.json` beside it.
- Warning: bilingual line per pre-existing red (names + ledger path), shown as notice and kept in the gate row detail; refused files carry a bilingual suffix (green on live / touched / no live verdict + reason).
- Wiring: `landFleetPortsV1` (command) gives every land/check/batch the baseline port; `land verify` (files already live) gets none, so a red there still fails. `landRunGatesV1` without the port behaves exactly as before.

## Files (stage: 3 live bases + 6 new)
gates/🟦️.ts (port type + judge split, ~6 lines), ⌨️command/🟦️.ts (landFleetPortsV1), 🛰️remote/🟦️.ts (no overlay for an empty delta); new: 📒️baseline/{🟦️.ts, 🧬️schema/🔣️.json, 🧪️tests/{🟦️.ts, 🔣️.json, 🐍️.py}}.

## Proof (coordinator, load 26-37, one process at a time, nice 10, overlay built by the land tool's own landBuildOverlayV1 from live + stage, live bases hashed before/after = unchanged each run; script T/🧰️scripts/H363/prove.ts)
- Own test file 📒️baseline/🧪️tests: 15 tests pass (schema under in-repo validator + Ajv with mutations; table vs TS vs Python oracle; scenarios: live-red unrelated test -> lands with warning (en + de) and ledger entry; stage-caused red -> refused; touched test red on both -> refused, live not asked; touched fixture folder -> refused; new test beside live red -> refused for new only; unavailable live verdict -> refused, not cached; crash rules; cache once per live revision incl. member fixture change, file change, age; ledger since/drop; remote verdict / unavailable->local / silent / not-verified; fleet port empty delta without overlay; command wiring).
- Existing: land/🧪️tests 67 pass, suite-law tests 5+15+12+7+8 (4 suite law files + build tests) pass, predicted-wait 2, suite-law 6, inputs 4, claims 3, door 9, rust-change/land 3, test-file/affected 13 pass.
- Stage-restricted land typecheck (landTypecheckV1 on the overlay, 5 scripts, 20 files): passed 6.5 s ("1 errors elsewhere not counted" is pre-existing, not in staged files). No live file or budget table edited.
- NOT run: fleet worker proof of the empty-delta remote path (only a fake offload seam observes "no overlay"; real plain-checkout-test path is the existing default of the offload), `repo land check` (forbidden), the 24-file affected set beyond the files above.

## Open items
- The ledger only learns files that a stage run made red (lazy); a `repo land baseline` command that runs all files and fills it would give lanes the complete list (not staged).
- Name-level granularity: if a stage changes a fixture of an untouched-folder test and an already live-red test name stays red for a new reason, it is excused (touched = the test's own folder).

---
# Rev 2: `repo land baseline` and `repo land baseline --list` (stage-2)
ready to land (rev 2): /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H363/stage-2 — AFTER /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H363/stage (stage.json id "H363-baseline", stage-2 names it in `after`; its bases for command/baseline/schema are the stage-1 hashes, so land stage first). Not a batch of equals: stage-2 also edits land/🟦️.ts, land texts, operations catalog and the help snapshot fixture (live bases at 08:30).

- `repo land baseline`: files = every test file the suites tables of the test-file policy name (each owner root discovered, helpers excluded; `landBaselineFilesV1`), checked in chunks of 24 (`fillChunk`) through the same port as the gate (idle fleet workers with an empty delta, else here on the live tree). A file with a current live verdict is skipped, each chunk is stored when done (verdicts + ledger), so a cancelled/interrupted run resumes; progress line after each chunk (bilingual); Ctrl-C/abort -> "cancelled" refusal (exit 2) with finished chunks kept; `--dry-run` counts total/known/missing only; `--json` prints the Summary document.
- `repo land baseline --list`: the ledger's live reds (file, failing tests, red since), en/de, `--json` = Ledger document; a red whose inputs changed on live is dropped from the list (read-only).
- Surface: new plain flag `--list` (land options, catalog flag + land flags + synopsis + two examples, usage texts en/de, help snapshot fixture regenerated: only the land/root rows changed, 20 diff lines).
- Files: new 📒️baseline/⌨️command/🟦️.ts, 📒️baseline/🧪️tests/🧺️fill/🟦️.ts; changed 📒️baseline/🟦️.ts (lookup + current helpers), schema (Summary, Plan, fillChunk, 8 texts), land/⌨️command/🟦️.ts (baseline keyword), land/🟦️.ts, land/📖️texts, operations catalog + help fixture.
- Proof (combined stage-1+2 overlay, coordinator, same method; live bases unchanged): baseline tests 15 + fill tests 6 pass (fill + resume after cancel, dry run, list en/de/json/stale drop, CLI wiring, Summary/Plan under in-repo validator and Ajv), operations tests 16 (help snapshots, catalog vs land option names) pass, land tests 67 pass. Stage-restricted typecheck of the combined overlay (8 scripts, 34 files) passed, 93 s ("1 errors elsewhere not counted" pre-existing).
- Not run: a full `repo land baseline` over the real ~thousands of files (would load the fleet); no real worker run.
- Note: a verdict key includes the whole member folder (parent of 🧪️tests), so a change to one test invalidates every test of that member's verdict (same as verdict-reuse).

---
# Rev 3 (stage-3): why H356's check still failed on a live-red
Log: W/🗑️generated/H356/check-sd.txt (tests gate, 793 s, lines 1039-1055). Findings:
1. The excusing worked: cut-order was reported "red on the live tree too ... the landing goes on" (the baseline split ran, verdict live-red). That line is printed INSIDE the failed gate, between refusals, so it looks like a refusal.
2. The gate failed for two OTHER files: (a) resident/🧪️tests/🟦️.ts was stopped after 120 s waiting for a capacity grant (expired, existing rule: an expired file always fails the gate), (b) host-capacity/🧪️tests/🖥️host-matrix failed in the overlay "without a named test" (output is only [capacity] grant noise) while the live baseline run passed (7 pass) -> classified stage-caused and refused. Both are load faults of a coordinator at load 36-60, not the stage.
3. Defects in my gate: (i) the refusal reason was appended AFTER the crash detail, and the gate cuts every detail line to 400 chars, so for crashes the reason was cut off (line 1055 shows no reason); (ii) a nameless crash that passes on the live tree is accepted as stage-caused on one sample, though a crash without a named test is the typical shape of a load/capacity fault.
Stage-3 (/private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H363/stage-3, bases = live 09:3x, 3 files + 1 new test dir):
- reason now stands in front of the crash detail (named failures keep the suffix; line cut keeps it);
- a nameless crash whose live verdict is green is re-run once on the overlay through the gate's own test port; if that run passes it is a flaky-crash warning (bilingual) and counts as excused, else refused as before. Named failures and crashes shared with live are never retried.
- Not changed (not baseline's): expired files still fail the gate; the first H356 refusal (a) needs capacity, not code.
- Tests: new 📒️baseline/🧪️tests/🩹️retry (4 tests: retry/no-retry/throwing retry, gate lands on flaky crash and refuses a repeated one, reason survives the 400-char cut) + rev 1/2 baseline tests (15+6) pass on an overlay.
