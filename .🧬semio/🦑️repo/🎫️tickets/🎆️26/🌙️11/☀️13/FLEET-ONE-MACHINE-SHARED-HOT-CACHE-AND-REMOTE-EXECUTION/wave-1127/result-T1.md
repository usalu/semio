ready to land: /Users/ueli/semio-wave-sp/1203/T1/stage

# T1: why U1 (and 3 earlier lands) were refused with `Export named ... not found in module`

## Verdict: neither (a) nor (b). It is (c): the land process runs an image of the implementation captured at launch, and a gate that crashed on a half-edited module of it was reported as a red gate.

Evidence:
- (b) is ruled out. The land process env has `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0` (checked with `ps eww` on a running land), and the captured runtime entry declares it as the only allowed environment (`captured entry` schema, `🎛️environment` law). No stale transpiler cache can be served to repo-launched bun processes.
- (a) is by design and not the cause. The land tool (gates, test-file runner) is the implementation of the process, captured live at launch; the overlay `~/.l-H403/o/3f08/U1` holds the stage under test and its test files run in it. The overlay held the export (mtime 14:38:31, 2 hits).
- Timeline of U1: `test-file/⌨️command/🟦️.ts` (imports `testFileSuiteMembershipV1`) edited 14:27:15, land started 14:31:43 (image captured: new command, old core), `test-file/🟦️.ts` (adds the export) edited 14:38:31, the gate loaded the lazy `import(command)` at 15:06 against the old core: instant `SyntaxError: Export named ...` after 0.01 s. A peer's two-file edit straddled the launch (the land itself printed "waiting for g1-m05's broken edit ... starting anyway").
- Same class, sized from `T/🗑️generated/H403/land-*.txt` (live-path `not found in module`): U1, H464b, H467b (`createTestFileCargoCountStreamV1`), H479b (`detachSchedulerExecutableV1`, module edited 07:28:31 during the 07:28 land end). 4 lands refused for a peer's edit, none for the stage. H448a2 (`landOwnerInputsV1`) and H448b (`handleTextV1`) name overlay paths: those are the stage's or overlay's own modules, likely genuine, not this class.

## Root cause in code
The door already restarts a command with a new snapshot when a module load fails half-edited (`isHalfEditedModuleLoadV1`, prefix `Export named `, in `🧷️format-stamps/🟨️.mjs` / `staleImplementationOfV1`). But `landRunGatesV1.timed()` caught EVERY error of a gate and turned it into a failed row, so the supervisor never saw the lazy-load error that happened 35 minutes into the land, and the stage was refused.

## Fix (stage T1, one file + one law)
- `🚉️land/🔬️gates/🟦️.ts`: in `timed`, an error that `staleImplementationOfV1` recognizes (half-edited module, stale implementation, escaped concurrent edit) is rethrown, so the front door restarts the landing with a new snapshot (bounded, announced EN/DE, the existing mechanism). Ordinary gate crashes stay red.
- `🚉️land/🧪️tests/🩹️half-edited-gate/🟦️.ts`: red before (rejects expected), green after; second test keeps an ordinary crash a red gate with its message. Run in an overlay: 2 pass; suite-law and capacity-not-run law files still pass (8 pass).
- The stage's base for the gates file is live `bc27f61b...`, the same base U3 has; U3 (queued) also edits that file, my two hunks are one added import and one added statement in `timed`, so `--rebase` merges three-way.

## Not done / caveats
- No in-process stale ESM cache exists to fix, and no per-snapshot transpiler cache is needed (already off), so no cost measurement applies.
- Other spawn sites of bun were not changed: children inherit the process env (`BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`); explicit `env:` replacements were not audited exhaustively.
- Still open (not this lane): the land starts after 121 s "tree still known broken ... starting anyway"; with the fix such a land recovers by restart instead of a false refusal.
