# Norm Product Gate Audit

## Supported product entry

Norm is a set of browser components hosted in Play, not a standalone CLI. `✏️s/🔌️plugins/📕️norm/README.md` identifies five components: `norm`, `norm-energy`, `norm-eurocode`, `norm-eurocode-structural`, and `norm-eurocode-materials`, covering 15 standards apps. The README calls for each app to boot in Play, load a curated example, draw the model, and switch examples and back. The EN 1993 editor's kind is `norm.en1993`.

## Most valuable acceptance

`repo run @semio-tech/norm-js:browser-acceptance` runs the shared two-human harness with supplied Hub and Play serve URLs, locale, kind, and ticket-local generated output arguments. See `✏️s/🔌️plugins/📕️norm/🧪️tests/🌐️browser/🟦️.ts`, `📋️arguments/🟦️.ts`, and `🧭️journey/🟦️.ts`. Its EN 1993 `heb240-compliant` journey checks five named editor windows, selection of member B1, a committed length edit, changed displayed utilisation, switching English/German, and three read-only viewer windows. This exercises the actual product path; it requires working Hub and Play services and is not a cheap isolated unit test. It does not cover all 15 apps, model drawing, switching examples back, or broader collaboration behavior by itself.

The cheaper executable prerequisite is `repo run @semio-tech/norm-js:test-browser-journey --language=en`: it validates the language-neutral fixture with Ajv, compares localized window names with the Rust catalogue, checks DOM selectors with jsdom, and validates arguments. It checks harness integrity, not the live product.

## Execution and limitations

On 2026-12-01, the cheap prerequisite was requested via repo. Its source snapshot completed, but capacity admission waited because it required 512 MB while the managed budget reported 3,136 MB negative spare and six jobs running. The request was cancelled while waiting to respect the no-heavy-admission constraint; no test ran and no pass/fail can be claimed. The live acceptance was not run because it needs running services and browser capacity. No independently demonstrated product defect was established in this audit.

The same browser prerequisite file then ran directly through `repo tools exec --light bun -- test` and passed all six checks, including validation through Ajv and DOM selector matching in jsdom. Two more direct runs used the registered wire-twin and drift files, and the package runner and catalogue files. All 11,957 wire-twin and drift tests passed. The four package and catalogue checks passed, covering the five descriptor files, 15 declared editors, route admission and the correspondence of all 15 native mutation catalogues with registered oracle vectors. A fourth direct run passed all 2,782 demo referential-integrity, visual import, scene-wire type and mechanical sample-pair tests. Full logs are `norm-browser-fixture.log`, `norm-wire-twins.log`, `norm-product-registration.log` and `norm-examples-visuals.log` in the ticket's generated directory.

Fresh loopback probes found HTTP 200 on the S host at 6073, while the managed Play example endpoint at 6070 and candidate Hub endpoints at 8080 and 8787 actively refused connections. No live EN 1993 editor, calculation, collaboration, or browser rendering evidence was obtained.

The time-travel contract, nested edit, deletion and inspector form suites passed all 15 checks. These cover the bilingual 15-app engineering matrix and its generated React and WebGPU ports, the pinned utilization-change witnesses, descendant edit admission, typed deletion and staged inspector behavior. The time-travel fixture maps its steps to the public browser harness. This run checked the fixture and harness wiring only. It did not launch either renderer or replay history. An HTTP probe against every port in the fixture returned connection refused on all 30 distinct loopback ports. See `norm-edit-history-contracts.log` and `norm-live-ports.log` in the generated directory.

The product README itself reports meaningful limitations: no normative value has been verified against the printed standards; drag commits affected fields separately; position persistence and some configuration persistence are incomplete; and some clauses remain unreachable from the model. These are documented limitations, not newly reproduced failures. Full Play boot, examples, rendering, editor/viewer behavior, and cross-component coverage remain unverified here.
