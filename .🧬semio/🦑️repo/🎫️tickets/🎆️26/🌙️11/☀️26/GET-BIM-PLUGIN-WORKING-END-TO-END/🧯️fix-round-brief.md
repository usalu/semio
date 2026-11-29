# 🧯 Fix Round Brief (bim model test failures)

Ticket folder `$T` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END` (repo root `/Users/ueli/Documents/semio`).
Model workspace: `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`.

## Evidence
- `$T/model-test52-failures.md`: one `##` section per failing test package, one line per panic (location :: message).
- `$T/model-test52.log` (24 MB): full output. `grep -n -A40 "<test name> stdout ----"` gives the whole panic of one test. Never read it whole.
- `$T/model-test-latest.md`: written by the coordinator's test loop after each cycle (cycle number, start and end time, failures). A cycle that started after your edits is your verification.

## Rules (hard)
- Read `/Users/ueli/Documents/semio/CLAUDE.md` first and follow it. Never edit `AGENTS.md`. No git command that changes the tree (no commit, stash, checkout, restore, reset). No worktrees.
- **Do not run `repo cargo`, `cargo`, `rustc` or any Rust build.** The host has 16 GB RAM and one build slot, owned by the coordinator's loop. A second build creates a second lane, doubles disk and RAM and kills both. You may run Python oracles and TypeScript tests through `SEMIO_LANGUAGE=en repo test-file <path>`.
- Fix the root cause: decide per failure whether the code or the expectation is wrong. The Python oracle (`🐍️.py`), the `🥒️.feature` and the schema (`🔣️.json`) are the authority over Rust and over committed fixtures. Never weaken an assertion to make it pass. Never delete a test.
- Committed exports that "drifted: rewrite it with BIM_BLESS=1": find why they drifted first. If the new output is right, list the test in your report under "bless"; the coordinator runs a bless cycle. Do not hand-edit binary fixtures.
- Fixtures and examples are handcrafted: fix every asset at once, no migration scripts, no compatibility layers, no legacy fields.
- Other agents edit the same tree live (last writer wins). Re-read a file right before each edit. Stay inside your assigned failures; if a fix needs a file of another group, make the minimal edit and say so in the report.
- Your Rust edits must compile without a compiler to check them: read the types you touch, keep edits small and exact.
- Framework panics (`semio-framework-value-retirement … controlled retirement abandoned before terminal-empty`, `UI value arena requires its actual registered Source`, `stack overflow`) are in scope: find whether bim misuses the framework API or the framework is wrong, and fix it where it is wrong.
- Concise code, no comments inside definitions, docstrings start with a unique emoji. Temporary prints start with `[DEBUG] ` and are removed before you finish.
- Write your report to `$T/<your report name>.md`: per failure the cause, the fix, files touched (created, updated, removed), what you could not resolve and why, and the bless list. Your final message is one short paragraph pointing at the report.

## Round 2 (11-28 14:00)
- Evidence for round 2: `$T/model-test54-failures.md` (failures of cycle 54, after round 1) and the full log `$T/model-test54-partial.log` (grep one test with `grep -n -A40 "<test name> stdout ----"`). Round 1 reports: `fix-io.md`, `fix-panels.md`, `fix-commands.md`, `fix-inferences.md`, `fix-exports.md`, audit `fix-round-audit.md`. A failure may be caused by a round 1 edit: check `git diff -- <file>` (read-only).
- Prototype builds carry no debug info now. All other rules above still hold, above all: no Rust build.
