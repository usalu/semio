# test-contract g5-print fork B

Cases: `🎓️thesis`, `🏷️page-chrome`, `🧩️frame-junctions`, `📝️assignment` under `🧰️framework/🛍️products/📓️print/🧪️tests/`.

## 🎓️thesis
- Oracle `ajv` (capability `thesis-declaration`, profile `ordered-json-v1`, both already registered). Ten scenarios: schema admission, preamble inference, invalid metadata refused (`@mode-error`), LaTeX interface keys, required-only declarations, bare-test envelope admission, command ownership, private owner inputs, rendering matrix (`@level-long`), publication products (`@level-long`).
- `🟦️.ts` is now a `defineTestAdapter` adapter (legacy `bun:test` blocks removed). Subject = owned `isThesis`/`thesisPreamble`/`validateJsonSchemaSubset`/`readSelectedBuildTargetModesV1`/production compiler; oracle = AJV (draft-07 and 2020-12).
- Moved: `🔣️.json` -> `🧫️fixtures/🔣️.json`; `📤️publication/🎨️paint/*` (paint facts reader, schema, vectors, its bun test) -> `🔨️modules/🎨print-design-token-paints/🎓️thesis-heading-paint/`. Importers fixed (`📤️publication/🟦️.ts`, `🔬️script-commands/🟦️.ts` suite list). Subtrees `🖨️rendering`, `📤️publication`, `🎟️birth`, `🧫️workspace` (and their `🚪️entry`) hold only `🟦️.ts` and stay as legal adapter module trees; their fixture imports now point at `🧫️fixtures`.
- Probe: `cases=1 blocking=0`.
- Weak spots: `rendering-matrix` and `publication-products` subject = production compile plus the independent PDF reader inside the legacy verify functions; the oracle side only counts AJV-admitted declarations plus a literal `rendered/published: true` (no registered PDF-reader oracle can exist: `pdfjs-dist` is production-runtime/tooling in the baseline). They were not run (they need private native authority and Tectonic); the genuine-authority `🚪️entry` bun tests are kept untouched.
- Orphan note for the parent: the thesis adapter no longer side-effect imports `🔨️modules/🎨print-design-token-paints/🧪️tests/🟦️.ts` (a bun test with no case of its own, still listed in `🔬️script-commands` CheckScript); it needs its own case in another change.

## 🏷️page-chrome
- Oracle `mathjs` (added capabilities `viz-page-chrome`, `viz-frame-junctions` to its entry; profile `floating-point-v1`). Eleven scenarios (outlines flattened): shared-rule-geometry/project-chip/empty-project-chip, page-surface-levels/article-surfaces, glass-chip-tokens, chip-frame-edges/heading-chip-edges/running-heading-borders, university-logo, header-zones.
- Moved `🔣️.json`, `en.tex`, `de.tex` -> `🧫️fixtures/`; legacy `verifyPageChrome*` exports kept (the quick pipeline verification imports them), `verifyPageSurface` is now exported. New default adapter: subject = fixture values / token-sheet macros / lint outcome of the legacy verifiers; oracle = mathjs arithmetic, AJV edge/zone admission, original logo file digests.
- Weak spot: the LaTeX source-lint parts compare `{ok:true}` against the verifiers' outcome (oracle side is a literal acceptance); the numeric, token, edge-set, zone and logo parts have independent oracles.

## 🧩️frame-junctions
- Oracle `mathjs`, capability `viz-frame-junctions`, profile `floating-point-v1`. Twelve scenarios (outlines flattened). Six are source-lint (`latex-frame-sources` handler shared); `junction-top`, `accent-edges`, `text-column`, `edge-samples`, `list-cells`, `row-tiles` have mathjs/AJV oracles.
- Moved `🔣️.json` -> `🧫️fixtures/`; exports `frameJunctionTop`, `frameEdgeColor`, `edgeClosedByFooter`, `verifyFrameJunctions` kept.

## 📝️assignment
- Oracle `ajv` (capability `parametrization-assignment`, profile `ordered-json-v1`; mathjs also lists the capability). Ten scenarios; metadata-schema/invalid-declaration/escaping/pdf-metadata/matrix compare owned code with AJV and mathjs; LaTeX-structure scenarios compare plain `includes` with AJV `pattern` location of the same needles.
- Moved `🔣️.json` -> `🧫️fixtures/`; legacy `bun:test` blocks replaced by the adapter.

## Verification status
- `🎓️thesis`: probe `blocking=0` (run completed).
- `🏷️page-chrome`, `🧩️frame-junctions`, `📝️assignment`: probes queued sequentially in the background (the machine held `repo` behind capacity waits for 40+ minutes: `not enough free memory`); results land in `🗑️generated/test-contract/g5-print-B/probe-<case>.txt` when they finish. UNVERIFIED at report time: contract probe, `repo typecheck` of the touched TS, and every `test-parity` run (no case executed). Expected clean by inspection: every case dir now holds only `🥒️.feature`, `🟦️.ts`, `🧫️fixtures/` (thesis also the adapter-only module trees), features carry capability/oracle/comparison tags and `@id/@level/@mode` per scenario, oracle capabilities/profiles are declared (ajv: thesis-declaration, parametrization-assignment; mathjs: viz-page-chrome, viz-frame-junctions, parametrization-assignment).
- Runtime risk to check first when capacity returns: handlers reading `import.meta.url`-relative `.sty` files and the thesis heavy scenarios running under `ctx.invocation` instead of the private native authority of the legacy `🚪️entry` tests.
