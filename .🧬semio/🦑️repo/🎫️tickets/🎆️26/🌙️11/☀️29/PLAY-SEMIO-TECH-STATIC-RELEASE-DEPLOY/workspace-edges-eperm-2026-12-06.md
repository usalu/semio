# Workspace-edges readdir EPERM (2026-12-06)

## Cause
- The `dependencies:workspace-edges` walk (`publishJavascriptDependencyExportsDescriptorV1`, `📦️dependencies/💾️storage/🟦️.ts`) scans generation directories through `directory.scan()` of the descriptor module. It only descends real same-device directories (no links), so it cannot leave its declared roots.
- A read-only `readdirSync` walk of all four fresh generations (`afb9a60f` 66750 entries, `dc3669fe`, `adbf86a2`, `adb26301`) found no unreadable directory, so no TCC path, restrictive mode or placeholder exists there.
- The native `readdir` loop read `errno` after a NULL return without the double-read rule that `settleNativeCallV1` applies to `fstatat`/`openat`. The runtime overwrites `errno` between the call and the read (measured earlier: 1 to 3 per 1 000 000 failed calls). One walk of about 66k entries over several hundred directories hit a fake EPERM at an ordinary end-of-directory. The failure carried no path, so it looked like a permission problem.
- Not reproduced deterministically (it is probabilistic by nature); the conclusion rests on the clean read-only walk plus the measured errno corruption already documented in the module.

## Change
- `📁️descriptor/🟦️.ts`: new `settleNativeReaddirV1` (a nonzero end-of-stream errno fails only when two reads in a row agree; a repeat that gives an entry or a clean end wins; bounded by `maximumErrnoAttempts`), new `boundedFailurePlaceV1`, and enumeration `readdir` failures now read `Relative filesystem readdir failed (EPERM) in <bounded directory> after <n> entries`. Other operation messages are unchanged.
- `📁️descriptor/🧬️schema/🔣️.json`: `RelativeProtocol.maximumFailurePlaceUnits` = 160.
- `🧪️tests/🎯️errno-consensus/🟦️.ts` and `🐍️oracle.py`: stream rule tests, a 400-case seeded Python oracle comparison and a bounded-path test.

## Tests
- `repo test-file` errno-consensus: 7 pass. descriptor and denied-entry tests: 8 pass.

## Rerun
A rerun should pass this step. If EPERM is real for a directory, the error now names it (tail 160 units) and the entry count, and two equal reads are required before it is raised. Nothing was built or installed.
