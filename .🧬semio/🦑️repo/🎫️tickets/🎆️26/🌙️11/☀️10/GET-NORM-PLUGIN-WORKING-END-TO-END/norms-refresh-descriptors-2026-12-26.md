# Scoped Norms release descriptor refresh

The new `@semio-tech/semio-tech-norms:refresh-release-descriptors` target selects the five component IDs from the authored Norms manifest roster, checks the planned package names and manifest paths against that exact roster, and runs the existing model descriptor operation with the real release Original and repository compiler runtime entries. The normal owner preparation chain runs before capture. The operation rejects failed members and a staged count different from the selected roster; the generic descriptor operation exposes optional typed plan and outcome checks without changing existing callers.

The target has no additional graph dependency on the descriptor emitter: the ordinary release component driver, when the plan has no emitter job, ensures a fresh emitter against its source snapshot and builds it if necessary. This is separate from the prototype-only pinned-emitter path.

Use the normal named graph route:

```sh
repo --tool=nx run @semio-tech/semio-tech-norms:refresh-release-descriptors --configuration=release
```

This command has not been executed. The native retained-current shortcut has not been established as issuing the Script Original needed by this command; direct bare Script invocation previously failed that authority check. The new target is also absent from any already sealed graph until graph publication.

The focused Bun fixture test passed: three tests, 39 assertions, including independent AJV and SQLite checks, real authored manifest selection, exact plan validation, and partial outcome rejection. No build or Pages staging was started.

Changed implementation: `🏢️semio-tech/📕️norms/📋️project.json`, `🏢️semio-tech/📕️norms/📜️release.ts`, `🏢️semio-tech/📕️norms/📇️catalog/✍️refresh/` (implementation, schema and tests), and `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` (optional plan and outcome checks).

## Explicit root component release birth

A fresh root Script may now issue the existing Native Build Original for `components describe` only with explicit distinct finite IDs, `--profile release`, `--facet model` and an absolute canonical `--snapshot-root`. The issued selection and only launch are the exact original argv; conflicting build mode is refused. Other forms keep their existing routing. The standard ComponentsScript network gate and compiler runtime authority remain.

For that form, the script retains the managed checkout, checks its receipt and derives the cut-projected component plan. Its `describeComponentsV1` hooks require the live plan to match the held plan exactly and require every unique expected package release staging result with no failed members. The normal driver subsequently verifies the retained checkout and holds its Cargo registry custody. The held-root path does not run `prepareComponentOwnersV1`: the identified previous prepared cut is external operational evidence, not a preparation receipt proven by this route. No output is claimed until the actual run succeeds. The existing publisher settles each descriptor pair separately using staged temporary files and sequential renames; it does not provide an atomic transaction across components (or across the two renames).

Four focused tests with 39 assertions pass, including the real birth issuer and composer, Ajv schema and independent SQLite selection oracle, mismatch and partial outcome cases. No compiler, graph, or root release command was run.

The root issuer rejects authored capability data with any additional launch; the root composer and real issuer are both exercised by the focused tests.

## Fresh selected source mode

The finite root release request accepts exactly one of `--snapshot-root <absolute>` or `--snapshot-sources`. For explicit capture, the exact original argv remains the only issued launch. The ComponentsScript requires a live Original and no inherited run-source override, invokes `captureComponentRunSourceV1` once for the selected IDs (including the existing owner preparation and lock settlement), retains and verifies the returned managed cut, compares its plan and checks the full outcome. It converts the internal describe segments to the held-root form so the driver does not repeat preparation. A preexisting held-root request keeps its original path.

The schema-backed neutral fixture includes both modes, conflict and duplicate refusals; Ajv, independent SQLite and actual Original issuance tests passed under a 256 MB capacity grant: five tests / 52 assertions, run `20261226T235116706Z-22513-oqbu49`. No compiler or live capture was run by this test.
