# 📋️ Norm lists in hub, framework and norm tests after the split

## Changed
`H` = `🌎️hub`, `N` = `H/🧩️compositions/📕️norm`, `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `O` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `P` = `✏️s/🔌️plugins/📕️norm`.

- `N/📦️packages/🟦️typescript/📋️project.json`: cwd moved to `🟦️typescript`; targets `check` and `surface-render-test` removed; taxonomy generator inputs name the generator and its schema.
- `N/📦️packages/🟦️typescript/📜️script.ts`: `test` runs the six plugin crates from the roster; the two classes of the vanished crate removed.
- `N/🧪️tests/🔬️rust-package-commands/{🟦️.ts,🧪️tests/🟦️.test.ts}`: plugins and family owner read from the roster.
- New `N/🧪️tests/🧩️composition/🟦️.test.ts` (roster, schema with Ajv, identities, crates, hub members, apps).
- `H/.config/nextest.toml`, `H/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts`, `H/🧩️compositions/🧪️tests/🧫️fixtures/📇️ownership/🔣️.json`.
- `H/🧪️tests/🔄️catalog-live`: index groups `norm` (6), `eurocodes`, `building-energy`, `product-data`; play recipes for the three new groups (anchor in group, `retained` empty, subsets before `norm`); `scope.json`, `norm.test.ts`.
- `L`: cargo `⏱️budget`, both `testPolicy.json`, `⏱️test-level-budgets` fixture, profile schema, profile tests and fixtures, birth `sourceCutScopes.norm` (now all six; it named three of five before), prepared-cut test (roster), `🎯️norms-selected` (roster instead of `componentNames`), transaction taxonomy snapshot fixture.
- `O`: driver-stages `🧫️fixtures/🔣️.json`, program matrix `🟦️.ts` (roster) and `🧮️program-matrix.json`.
- `🧰️framework/🛍️products/📓️print/🔮️oracles/🔣️.json` (script path).
- `P/🧪️tests`: typescript-package-commands, package-runner and visual-imports read the roster; package-runner fixture lost its descriptor list; browser-routes command addresses use `norm-energy`. `P/README.md` (en, de).

## Left alone
- Arbitrary example ids: kernel io test, retained-browser test, birth `components describe norm` parser cases, cut scope name `norm` in cut-route, job-slots and stage-memory keys, ecma fixtures, invalid registry fixture (`semio-hub-norm` is a wrong package on purpose).
- Recordings: ceiling-cancel, history-profile, driver-stages `🔣️real.json`, task-plan-real, release-commands, browser-routes terminal fault.
- Outside scope: `P/⚖️compliance`, `P/🔮️oracles`, `P/🗿️artifacts`, `✏️s/🧑‍💻dev`, `🏢️semio-tech`.

## Derived files, not hand-edited
- `L/🔣️schema-catalog.json`, `📓️schema-catalog.md`: `repo ./📜️script.ts schema generate`.
- `🗂️schema-document-index`: `repo run @semio-tech/dsl-derive-rs:generate-schema-index`.
- `📋️build-owners.json`: `repo ./L/⚖️laws/📜️script.ts verify build-owners sync`.
- `🔒️dependencies.json`: `repo ./L/⚖️laws/📜️script.ts verify dependencies write-baseline`.
- `L/🔣️taxonomy.json`: no generator found. In `semanticDirectoryMemberKinds.deployed-module-members.memberNames` remove `📕️norm` and add `⛰️norm-eurocode-ground`, `📇️norm-product-data` (the snapshot fixture already has this).
- Component `🔣️.json` and `🛂️.descriptor.semio` under `N/🧩️extensions/*/🧩️component`: missing for `📇️product-data` and `⛰️eurocode-ground`, old identities in the others. Generate with `repo ./O/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts pass --workspace 🌎️hub/Cargo.toml --component <plugin>` (builds with cargo, not run). Only `📒️energy` declares a `component-pass` target.

## Tests (plain `bun test`; `repo test-file` gave no result within 3 minutes)
Pass: new roster test 4/4, play scope 3/3, catalogue index 9/9, publish proofs 5/5, cut-route 5/5, xlsx-scope 1/1, norms-selected 3/3, visual-imports 3/3, number-classes 16/16, component birth 5/5, test-level budgets 1/1.

## Failures
Need generated descriptors:
- `catalog-live/📋️index/norm.test.ts`: `norm-eurocode: emitted descriptor JSON and pack forms disagree`.
- `P/🧪️tests/🔬️package-runner`: product-data descriptor missing.
- Composition ownership check: stops at `semio:norm-product-data` (no descriptor).

Not caused by the split:
- rust-package-commands 2/3: no edit rule for `vdi3805` `change-curve-points`.
- Profile tests 21/25 and regular-wasi-lean 5/9: tests expect thin prototype links for packages the profile schema now lists as lean or local (energy, stdio-bim, shooting, remodel).
- Prepared-cut test 1/14: `readmitPlaygroundClosureV1 is not defined` in the test harness.
- Retained preflight 1/2: expects 3 entries, gets 0.
- Program matrix: `normSnapshot` looks for `📸️snapshot/➡️after/🔣️.json`; fixtures are now `🔣️.after.json`, so no `setSnapshot` argument is staged.

Not run: Rust tests, browser tests, oracle governance (printed no result).
