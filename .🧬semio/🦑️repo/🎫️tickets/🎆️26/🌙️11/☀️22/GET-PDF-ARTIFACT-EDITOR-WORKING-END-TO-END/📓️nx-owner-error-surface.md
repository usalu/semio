# Nx owner executor: errors surfaced, implementation drift is information

## Surfaced errors

`executeOwnerArgumentsV1` and `executeLiteralBuildArgumentsV1` (`⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🟨️.mjs`) no longer swallow failures. The new leaf `📤️arguments/🧯️surface/🟨️.mjs`:

- watches the task's process descendants (parent table sampled every 2 s, because an orphan is reparented and no longer reaches the task);
- on a thrown delegate or a `success:false` result prints (catalog `bootstrap`, keys `nx.owner-task-threw`, `-failed`, `-orphans`, `-orphans-left`, en+de) the task, the child exit status (with the signal name when the status is above 128) and the error with its whole `cause` chain;
- when descendants outlive the task, reports them, sends SIGTERM (Windows: `taskkill /T /F`), waits 5 s, then SIGKILL, and reports any that stay;
- a failing receipt settlement is printed too (it was `.catch(()=>undefined)`).

Tests: `📤️arguments/🧯️surface/🧪️tests/🟦️.ts` (4 pass): failed result, thrown error with cause, a real orphaned child that is reported and killed, the process-table walk and the en/de texts.

## Root cause of the vanishing tasks

Four in-process guards threw when a peer edited a file after the process had loaded it:
`Loaded private Nx task Source changed` (task arguments), `Loaded private Nx dependency Source changed` (implementation), `Loaded private Nx argument Source changed` (`🏗️build/📤️arguments`), `Loaded neutral orchestration Source changed` (`🏗️build/📥️caller/📤️orchestration`). They run before the child is spawned (`issueNxBuildOrchestrationV1`, the graph-pin callback) and the thrown text was hidden by the repo's task output streaming. On a tree that peers edit, any task starting 60 s into a build after an edit of one of those 18 files fails. r42's `workspace:deps-wasm:prototype` only shows the build-catalog line "The sources of the build implementation moved while this task was running", not the guard error, so this is the strongest candidate, not a proven one; the new surfaced output will show it if it is something else.

The guards protected a property that already holds: the process runs the code it loaded into memory, and the identity it returns is the hash of exactly that code (`loaded*`). A later edit on disk cannot change what the process runs. So the guards now only inform.

## Fix

New leaf `🏗️build/🧭️implementation-drift/🟨️.mjs`: `observeImplementationDriftV1(unit, loaded, current, say)` computes the live identity, says once per unit and process (catalog `build`, `implementation.drift`, en+de, level info) that the sources moved and the task keeps running with the loaded version, and always returns the identity of the loaded code, so cache keys keep naming the code that really ran. The four guards call it instead of throwing. Tests: `🏗️build/🧭️implementation-drift/🧪️tests/🟦️.ts` (case table: same, moved, unreadable; once only; texts in en+de).

Not changed: child `repo` script processes still admit the current closure through the existing re-admission (`closure.readmitted`, `🏗️build/📥️source/🔏️closure/🛂️readmission`), which already takes a fresh consistent capture instead of failing. Executing every child from a pinned snapshot copy is a larger change and was not done.

## Edit-restart wording (nx failure-tail)

Canonical English text is now "then restarting with a fresh snapshot" (churn `🧾️refusals.json`). The nx fixture `🧪️tests/🔣️.json` (all 70+ copies) uses it, and the "kept once" test splits on the stable prefix "Another process kept editing" instead of the restart wording. `🔧️tools/🧶️nx/🪵️failure-tail` tests: 11 pass, interruption 5 pass, summary 7 pass.

## Verification

Bun (repo-pinned) with `SEMIO_TEST_ARTIFACT_DIR`: surface 4, implementation-drift 4, failure-tail 11/5/7 pass. The pre-existing `📤️arguments/🧪️tests/🟦️.ts` suite cannot run under raw bun in this shell: it fails before reaching the executor with `Original bounded Nx namespace required` (Nx needs `SEMIO_NX_FIXED_STORAGE`/`NX_CACHE_DIRECTORY` that only the `repo` test runner sets) and one case waits 180 s for a slice worker held by other agents. It needs a run through `repo test`; the executor changes are covered by the surface tests, which call `executeOwnerArgumentsV1` directly.
