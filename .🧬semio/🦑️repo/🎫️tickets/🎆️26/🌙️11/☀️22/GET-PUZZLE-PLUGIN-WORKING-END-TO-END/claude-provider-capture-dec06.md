# Provider capture blocker (2026-12-06)

Root cause: `repo` runs a sealed implementation snapshot. The provider loader (`framework/modules/process/providers`) requires designated provider modules by computed path; its ComputedImportSites row had `roots: []`, so the snapshot held no provider module and the Cargo manifest check refused `repository-tooling/provider`. Live-tree edits reach commands only after promotion (`SEMIO_REPO_SEAL=promote`).

Fix: the row's roots in the authorizers schema now list the designated provider modules from `process/providers/designation` (all except `styling-python`: its closure needs `@semio-tech/ui-styling/builder/python/contract`, which the command capture does not declare, and it made promotion fail). Test `the provider loader roots equal the provider designation` in authorizers `tests/closure-law` asserts roots equal designation minus that one named exclusion.

Verified: after promotion the repro passes the Cargo check and import check ("All imports resolve (3697 files)"), then waits on the host warden for the graph slice.

Open (not mine): closure-law test has other failures from peers (land/image row root, replication test-site specifiers, cargo-workspace provider closure pulls a capabilities test importing ajv).

## Follow-up (same day)

- WASIp2 regression "captured command exceeds the bound of its publication": not caused by the provider roots. The check is `capturedCommandLineFitsV1` (limit 32767 characters, `build/sealed/🔣️.json` maximumCommandLineCharacters); the loader program is passed inline on the command line and is now 35.8 KB (26.3 KB on Nov 5), grown by the peer edit of `build/source/closure/bun` (15:24). Sealed snapshots are 52-54 MB, under the 96 MB bound. Fix owner: shrink the loader or publish it by file/descriptor.
- A probe capture of the cargo-workspace provider with installed packages holds no test files; the `ajv` failure appears only in the non-installed closure-law test (cargo command entry). Suspected edge: production `📜️script.ts` files import `🧪️tests/🔬️script-commands`, which dynamically imports `capabilities/🧪️tests`; the fix is to move script-commands out of `🧪️tests`. Not done.
- Open: styling-python root, closure-law failures, descriptor-verification test run (graph read waited on the host warden).

## Follow-up 2 (Dec 06, closure-law green)

- styling-python: the declared-package failure does not reproduce. The package `@semio-tech/ui-styling` is a root workspace member (private, exports map lists `./builder/python/contract`), the installed capture of the loader with all 9 designated roots resolves and snapshots (3747 files, 43 resolutions). The exclusion is removed; the test now asserts roots == designation exactly.
- ajv edge: not a script-commands edge. Production modules (`ui/contract/retained/wire/typed/🟦️.ts`, replication, actor lifetime, `os/🟦️.ts`) dynamically import their in-source test files inside `if (import.meta.vitest)`; the loader's scanner defines that constant undefined so those sites are dead and never captured. The oracle `astSitesV1` (sites/tests/oracle) did not mirror that, so the law reported them as unresolved; it now skips `if (import.meta.vitest)` blocks. No production to test import edge exists in the captured command closures (the green law asserts it).
- land/image row: the owner is only reached through the build door (`door/🟦️.ts` light-command loaders), which is no command kernel. The law now also captures `door/🏃️main/🟦️.ts`; ten computed sites in that closure were declared (`roots: []`) and the stale row `discovery/runtime/verification/🟦️.ts` (in no command closure) was removed.
- Graph roster companions are captured as data (empty import map), so the literal-site check skips them while still counting their computed sites.
- Result: closure-law 9 pass / 0 fail.
- Descriptor consumers (descriptor-verification plus localized-label-descriptor, consumed-topics-for-app, manifest localized-labels, pane-eligibility): promotion succeeded, but the run stops after the graph slice with "Internal error: The installed repo launcher (1.0.0) is older than this checkout needs (1.1.0). Nothing was published; rebuild the launcher first" (🚀️launcher/📥️install script). Rebuilding needs Cargo, which was off limits; rerun the five files after the launcher rebuild. Not run, so no pass counts.
