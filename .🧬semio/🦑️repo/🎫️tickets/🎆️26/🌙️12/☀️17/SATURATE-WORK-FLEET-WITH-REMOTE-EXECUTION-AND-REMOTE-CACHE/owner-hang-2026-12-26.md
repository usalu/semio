# The plan owner that did not finish (26 December, g1-server)

Nothing was landed and no live source was edited. `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`.

## Finding

- **Owner:** `@semio-tech/semio-tech-play`, the target half with 30 targets (65th owner of the plan). Found by replaying the closure walk with the stored records: 143 stored halves answer, 64 owners complete as in `hub.log`, the next question has no record.
- **Cause:** its 28 `component-pass-*` targets take `🧰️framework/**/*`, `✏️s/**/*`, `🌎️hub/**/*` as inputs without `sourceInputObservation: "freshness"`, so every matched module (22,058 each, 22,138 distinct) counts as compiled. `L/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs` then read, parsed and resolved every module once **per target**: 617,752 queued visits.
- **Profile** (in-process, same snapshot): native-preparation 32 s CPU for 3 targets (retaining memoized rows), source-inputs glob walk, source closure (`relativeScriptInputs` → `walkImportsV1`, once per module, no per-target repetition seen), then the per-target walk. A first harness without the validation round overstated native preparation (349 s); discard that number.

## Measured (same half, 30 targets, nice 10, load 47 to 70)

| Variant | Wall | Note |
|---|---|---|
| Today | unfinished after >80 min (hub run, 62 CPU-min) | |
| Shared module edges, compile role unchanged | 1557 s | native-preparation 77 s, source-inputs 90 s, source-closure 848 s, compile walk ~540 s; 23,177 module reads for 656,402 visits |
| Passes declared `freshness` (not recommended) | 491 s | drops derived tasks, see below |

The last change in the stage (the file check moved into the shared read) is not in the 1557 s.

## Why `freshness` must not be applied as is

With the compile role each pass gets 65 derived generated-task dependencies; 52 are declared nowhere else (`component-pass-dependencies.json`). They add `dependsOn` and `{input:"default",projects:[producer]}`. `owner-hang-play-freshness.patch` alone removes both. The file set matched by the declared inputs is unchanged (109,990 files both ways; a changed file under `✏️s` changes the digest either way, checked with the repository matcher).

## Stages under `~/.local/share/semio/`

- `owner-hang-stage` (base live; already taken into `common-batch-5a1-stage`): path rows proven once per read on a frozen source, owner name in the progress line. Measured on real records: a second owner with 50,977 path rows drops from 9.8/13.4 s to 5.5/3.3 s; the 199,159 rows of the largest record take 27 to 77 s. It does not explain the hour.
- `owner-hang-2-stage` (11 files, base live, no file shared with 5a, 5a1, 5a2, 5b, 5c): `🔗️shared-edges`, the discovery walk using it, two tests of it and the law `🚪️admission/🧪️tests/🌍️whole-repository-inputs` with 70 known offenders.

## Tests (scratch copies or live tree with the staged module preloaded)

| Test | Result |
|---|---|
| shared-edges, 2 tests with Python oracle | pass |
| targets fixture, live walk and staged walk | 1 pass each |
| existing discovery tests with the staged module (split-halves, command-halves, body-edits, owner-names, observation, shared-catalog, source-matches) | 21 pass, 0 fail |
| law, 2 tests with Python oracle | pass |
| on the real half, `generatedDependencies` of `build` equal the stored record made before the change (11 tasks) | equal |

Not run: typecheck, `repo stage test`, suite-law. Those are the gates.

## Targets with whole-repository inputs and no `freshness` (70)

Module counts: TypeScript and JavaScript files of the snapshot matched by the expanded patterns (own matcher, approximate).

```
@semio-tech/procedural-js 2 targets; matched modules (count of targets): {23061: 2} ; test-renderer-contract, canonical-architecture…
@semio-tech/raster-js 2 targets; matched modules (count of targets): {22876: 2} ; test-renderer-contract, canonical-architecture…
@semio-tech/repo-lib 6 targets; matched modules (count of targets): {22712: 3, 9838: 1, 36512: 2} ; lint-dependency-direction, canonical-architecture, lint-framework-neutral-product-direction, check-ui-primitives, test-fixture-placement, test-mutation-fixture-…
@semio-tech/s-dev-composition 15 targets; matched modules (count of targets): {13137: 14, 34130: 1} ; journeys-generation2d, journeys-generation3d, composition-check, mcp-client-e2e, source-check, catalog-check, jack-graph-check, typecheck, generate-playground-s…
@semio-tech/s-plugin-composition 2 targets; matched modules (count of targets): {34370: 2} ; test, test-layout-catalogue…
@semio-tech/semio-tech-play 28 targets; matched modules (count of targets): {21795: 28} ; component-pass-hub, component-pass-flow-extension-bim, component-pass-flow-extension-list, component-pass-flow-extension-brep, component-pass-flow-extension-dic…
@semio-tech/stdio-plugin 2 targets; matched modules (count of targets): {32697: 2} ; home-io-surface-check, home-io-surface-native-check…
os-hub-ts 1 targets; matched modules (count of targets): {34544: 1} ; typecheck…
repo-policy 12 targets; matched modules (count of targets): {35603: 12} ; semantic-vocabulary, verify-taxonomy-report, verify-taxonomy-enforce, verify-taxonomy-implementation-report, verify-taxonomy-implementation-enforce, verify-pack…
```

The counts in the last column say how many targets of the project match how many modules. A plan that asks for one of these pays the source closure and the walk; with `owner-hang-2-stage` once, not per target.

## Open

- Whether the component passes need the 52 derived tasks, or should declare them.
- The source closure (848 s) is one walk over 22k modules, and the compile walk traverses the same modules again with other resolution rules; merging them changes output rules and was not attempted.
- Native preparation re-retains memoized rows on every hit (about 77 s here).
