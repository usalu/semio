# Lane BN3: does `repo cargo` refuse over-limit test builds? (12/12)

## Answer 1 (decisive): the installed `repo cargo` does NOT refuse; the source says it should, once installed

- **Empirical (installed binary `~/.local/bin/repo`, 12/10 05:56, predates BND 12/11):** `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --no-run -p semio-s-artifact-norm-en1993-mut-general-materials` (34 files > 32) was not refused. It went straight into the native capacity queue (`[tools] cargo waits for machine capacity`, 3 min of `[capacity] waiting ...`, never a `source.boundary-exceeded`). I killed it (exit 130) before it compiled. Log: `🗑️generated/bn3-run1.txt`. A refusal is a pre-dispatch throw; 3 min in the queue proves none exists on this path.
- **Why:** `repo cargo` is a native Rust verb (`runNativeCargoWordsV1("cargo:command", ["cargo",...])`, process `.../repo/g/<digest>/repo cargo ...`). The boundary counter lives only in TypeScript; no `.rs` under `🧰️framework` enforces `maxSourceBytes/Files/ActiveLines` (grep: only `io/binary/source` and `pixels/image/decode`, both unrelated). BND's `admitCargoBoundaryEarlyV1` is wired in `runRepositoryCargoCommandV1` and `runRepositoryCargoTests` (`🏃️process/🦀️cargo/🎟️admission/🟦️.ts` lines 23 and 36) and runs before the native verb **only on those TS paths**; BND itself noted "not run through the installed repo binary (needs install)".
- **Would the source refuse tests?** Yes, by design. Run directly with bun (`🗑️generated/bn3/early.ts`): `test --no-run -p <crate>` and `check -p <crate>` both throw `breach process.source.boundary-exceeded {crate, files:34, maxFiles:32, ...}`. `cargoBoundaryKindsV1` adds `lib-test` and `test` entries for verb `test`, `--tests` and `--all-targets`; `limitsMeasureCrateV1` measures `lib-test` as the lib closure with cfg `test` (inline `#[cfg(test)] mod` files, `#[path]` test files), and takes the peak over entries. So test builds are refused exactly like production builds once BND is installed AND the invocation goes through the TS provider (repo test / repo run paths); the native `repo cargo` entry stays unguarded unless the Rust verb calls the TS check or gets a Rust twin.
- **Policy intent:** counted. Schema `storage.sourceBoundary.unitLimits[].kind` is `enum [library, binary, test]` (policy.json already has `kind:"test"` rows); no test exemption exists in the schema. The per-unit install-flight admission (`readRustUnitSourceClosureV1`) therefore bounds test units too. Gap to close: (a) install BND, (b) make the native `repo cargo` verb call the same check (or port the counter to Rust), otherwise `repo cargo ... test` bypasses it. Note the flip side: with BND installed these 64 crates become hard-blocked for `check --tests`/`test`, and 1 (general-materials) is blocked even for plain `check`.

## Answer 2: test debt

Over-limit with test entries counted: **64 crates; 63 are over ONLY because of the test entry** (non-test lib/bin/build fraction <= 1.0; 0.03 to 1.00 of the limit, most 0.6-0.97); 1 (`semio-s-artifact-norm-en1993-mut-general-materials`, 34 files vs 32, non-test = same) is over even for production builds (BN2's 'no crate over' sweep missed it or it grew since). Today test builds are silently NOT blocked (native verb); after the install they are blocked. Every one of the 64 has real test code (test delta below; `semio-framework-value-tests`, `semio-plugin-declared-capture-tests`, `semio-plugin-native-identity-tests` are pure test companions with their own, smaller limits).
- Methodology: XSP's sweep (`🗑️generated/xsp/sweep-out.txt`, kinds lib,bin,build,lib-test,test,example,bench) re-measured with `limitsMeasureCrateV1` twice per crate (all kinds vs lib/bin/build) by `🗑️generated/bn3/analyze.ts`; results `🗑️generated/bn3/analysis.json`. Excess % = max over axes (files, bytes, active lines) of measured/limit - 1, at the peak entry (a `(test)` lib-test unit for most; a `tests/` integration entry for fem-2d-editor, fem-3d-editor, puzzle-3d-editor; the lib for general-materials). "Dependents" = workspace manifests (5379, outside `.🧬semio/`) naming the crate in a dependency table, an upper-bound regex count. "Test delta" = what the test entry adds over the non-test closure (files / bytes / active lines): this is the amount to move out (test files into a companion `-tests` crate, as SP2 did for `🧪️tests/`).

## Ranking (all 64, by excess %)

| # | crate | excess % | axis | test delta | non-test frac | dependents | cluster |
|---|---|---|---|---|---|---|---|
| 1 | semio-s-artifact-stdio-ifc4x3-mvd | 66.5 | files,bytes,lines | +16f/+163062B/+2836L | 0.956 | 1 | C1 |
| 2 | semio-s-artifact-puzzle-2d-text-inverse | 43.8 | files,bytes,lines | +17f/+123707B/+1224L | 0.966 | 9 | C2 |
| 3 | semio-s-artifact-fem-2d-editor-session | 33.9 | bytes,lines | +3f/+105401B/+1490L | 0.966 | 4 | C3 |
| 4 | semio-s-artifact-layout-layout-editor | 25.6 | bytes,lines | +7f/+76740B/+1097L | 0.963 | 8 | C2 |
| 5 | semio-framework-value-snapshot-read | 24.4 | bytes | +12f/+99409B/+1130L | 0.865 | 50 | C5 |
| 6 | semio-framework-value-retained-clone | 22.0 | files,bytes | +13f/+109963B/+690L | 0.801 | 57 | C5 |
| 7 | semio-plugin-declared-capture-tests | 20.4 | files,bytes | +18f/+154930B/+988L | 0.062 | 0 | C8 |
| 8 | semio-s-artifact-puzzle-2d-mutations | 19.3 | bytes,lines | +4f/+61195B/+816L | 0.959 | 16 | C2 |
| 9 | semio-plugin-reactor-lifecycle | 14.1 | bytes,lines | +7f/+47521B/+1071L | 0.874 | 47 | C8 |
| 10 | semio-s-artifact-stdio-pdf-testkit | 14.1 | bytes,lines | +10f/+169866B/+2569L | 0.625 | 11 | C4 |
| 11 | semio-framework-repo-cargo-unit-hashes | 13.7 | bytes,lines | +1f/+112929B/+1658L | 0.707 | 2 | C9 |
| 12 | semio-ui-retained-tree-tree | 13.7 | lines | +2f/+34868B/+936L | 0.902 | 2 | C10 |
| 13 | semio-framework-replica-engine | 13.0 | bytes,lines | +3f/+88139B/+1470L | 0.794 | 4 | C9 |
| 14 | semio-plugin-guest-contract | 13.0 | bytes | +8f/+85027B/+963L | 0.805 | 47 | C8 |
| 15 | semio-s-artifact-fem-3d-editor-visual-job | 12.1 | lines | +4f/+62053B/+848L | 0.909 | 4 | C3 |
| 16 | semio-renderer-wgpu-program-bridge | 11.8 | bytes,lines | +9f/+35174B/+680L | 0.984 | 31 | C10 |
| 17 | semio-s-artifact-stdio-ifc4x3-evaluator | 11.6 | lines | +5f/+97676B/+1915L | 0.637 | 1 | C1 |
| 18 | semio-framework-value-factory | 10.7 | bytes | +9f/+113968B/+842L | 0.672 | 41 | C5 |
| 19 | semio-framework-3d-brep-intersect | 10.4 | lines | +4f/+25141B/+578L | 0.960 | 10 | C7 |
| 20 | semio-s-artifact-stdio-pdf-mut-family-11 | 9.6 | files,lines | +18f/+15375B/+877L | 0.897 | 10 | C4 |
| 21 | semio-s-artifact-layout-layout-editor-commands | 9.4 | files | +3f/+6139B/+105L | 1.000 | 9 | C2 |
| 22 | semio-ui-wgpu-layout | 8.5 | lines | +4f/+68442B/+1163L | 0.794 | 49 | C10 |
| 23 | semio-os-store-sync-native | 8.3 | lines | +5f/+41247B/+769L | 0.891 | 2 | C9 |
| 24 | semio-s-artifact-stdio-ifc4x3-rules | 7.4 | bytes,lines | +13f/+222661B/+2981L | 0.303 | 1 | C1 |
| 25 | semio-plugin-interpreter-runtime | 7.4 | bytes | +6f/+50322B/+831L | 0.882 | 33 | C8 |
| 26 | semio-plugin-decl-views | 6.8 | bytes | +5f/+27552B/+206L | 0.963 | 90 | C8 |
| 27 | semio-framework-3d-brep-queries | 6.7 | lines | +6f/+37107B/+743L | 0.881 | 25 | C7 |
| 28 | semio-s-artifact-stdio-ifc4x3-exchange | 6.3 | lines | +7f/+60677B/+1071L | 0.796 | 2 | C1 |
| 29 | semio-s-artifact-norm-en1993-mut-general-materials | 6.2 | files | +0f/+0B/+0L | 1.062 | 2 | C4 |
| 30 | semio-framework-3d-mesh-clipping | 5.8 | lines | +1f/+37244B/+662L | 0.892 | 1 | C7 |
| 31 | semio-framework-3d-brep-engine | 5.5 | lines | +5f/+17050B/+233L | 0.997 | 76 | C7 |
| 32 | semio-framework-value-native-encoding | 5.5 | bytes | +7f/+80133B/+503L | 0.750 | 18 | C5 |
| 33 | semio-s-artifact-fem-2d-editor | 5.2 | bytes | +8f/+64748B/+968L | 0.805 | 5 | C3 |
| 34 | semio-os-mcp-plugin-runtime | 5.0 | bytes,lines | +6f/+35368B/+631L | 0.897 | 4 | C8 |
| 35 | semio-framework-repo-test-runner | 5.0 | lines | +3f/+60232B/+1057L | 0.785 | 4 | C9 |
| 36 | semio-framework-pack-record-retained | 4.9 | bytes | +4f/+98882B/+863L | 0.672 | 2 | C6 |
| 37 | semio-s-artifact-layout-layout-engine-export | 4.5 | bytes | +11f/+72788B/+743L | 0.767 | 5 | C2 |
| 38 | semio-framework-3d-brep-curve | 3.9 | lines | +5f/+54885B/+1123L | 0.758 | 45 | C7 |
| 39 | semio-s-artifact-stdio-ifc-4x3 | 3.8 | bytes | +6f/+47796B/+610L | 0.855 | 4 | C1 |
| 40 | semio-framework-value-tests | 3.5 | bytes | +20f/+268966B/+2897L | 0.031 | 0 | C5 |
| 41 | semio-s-artifact-norm-en1993-editor | 3.1 | files | +11f/+56990B/+946L | 0.688 | 5 | C4 |
| 42 | semio-s-artifact-stdio-bmp-mutations | 3.1 | files | +3f/+12503B/+145L | 0.938 | 4 | C3 |
| 43 | semio-s-artifact-stdio-ifc-4-model | 3.1 | files,bytes | +8f/+51681B/+603L | 0.820 | 30 | C1 |
| 44 | semio-s-artifact-flow-flow-mutations | 3.1 | files | +3f/+15979B/+93L | 0.938 | 9 | C3 |
| 45 | semio-s-artifact-fem-3d-editor | 3.0 | bytes | +5f/+62548B/+731L | 0.792 | 4 | C3 |
| 46 | semio-os-inference | 2.9 | lines | +3f/+82090B/+1083L | 0.668 | 1 | C9 |
| 47 | semio-s-artifact-stdio-pdf-xref-stream | 2.7 | lines | +9f/+34441B/+957L | 0.787 | 2 | C4 |
| 48 | semio-framework-io-control | 2.6 | bytes | +9f/+121502B/+666L | 0.563 | 24 | C6 |
| 49 | semio-s-artifact-gis-gisterrain-editor | 2.4 | lines | +7f/+26210B/+861L | 0.809 | 1 | C3 |
| 50 | semio-s-plugin-norm-compliance | 2.2 | lines | +6f/+67537B/+1525L | 0.641 | 336 | C4 |
| 51 | semio-os-run | 1.8 | lines | +1f/+77781B/+1204L | 0.717 | 2 | C9 |
| 52 | semio-plugin-native-identity-tests | 1.8 | lines | +3f/+43363B/+516L | 0.125 | 0 | C8 |
| 53 | semio-renderer-wgpu-icon-host | 1.6 | lines | +8f/+54197B/+1046L | 0.755 | 10 | C10 |
| 54 | semio-framework-pack-record-encode-cursor | 1.3 | bytes | +4f/+113665B/+904L | 0.579 | 2 | C6 |
| 55 | semio-plugin-host-guest-runtime | 1.1 | bytes | +1f/+3806B/+564L | 0.996 | 14 | C8 |
| 56 | semio-framework-manifest-app-surface | 0.9 | lines | +12f/+113253B/+1913L | 0.531 | 7 | C6 |
| 57 | semio-s-artifact-puzzle-3d-editor | 0.8 | bytes | +6f/+99585B/+1616L | 0.628 | 28 | C2 |
| 58 | semio-s-artifact-stdio-pdf-graph-projection | 0.6 | lines | +7f/+22335B/+531L | 0.874 | 15 | C4 |
| 59 | semio-framework-value-native-decoding | 0.6 | bytes | +2f/+4915B/+72L | 0.987 | 29 | C5 |
| 60 | semio-os-kernel | 0.5 | bytes | +6f/+108537B/+427L | 0.591 | 3192 | C9 |
| 61 | semio-framework-replication-mutation-messages | 0.4 | bytes | +9f/+85317B/+762L | 0.678 | 4 | C6 |
| 62 | semio-framework-io-sqlite-snapshot | 0.2 | bytes | +3f/+24898B/+113L | 0.907 | 25 | C6 |
| 63 | semio-framework-3d-mesh-document | 0.0 | bytes | +13f/+70152B/+476L | 0.820 | 4 | C7 |
| 64 | semio-s-artifact-stdio-xlsx-base-inferences | 0.0 | lines | +0f/+0B/+271L | 0.932 | 10 | C3 |

Secondary ranking by dependents (blast radius if the crate stays blocked): semio-os-kernel (3192), semio-s-plugin-norm-compliance (336), semio-plugin-decl-views (90), semio-framework-3d-brep-engine (76), semio-framework-value-retained-clone (57), semio-framework-value-snapshot-read (50), semio-ui-wgpu-layout (49), semio-plugin-reactor-lifecycle (47), semio-plugin-guest-contract (47), semio-framework-3d-brep-curve (45), semio-framework-value-factory (41), semio-plugin-interpreter-runtime (33).

## Clusters for parallel split lanes (<=8 crates, directory families)

### C1 ifc4x3 stdio artifacts (6 crates, worst 66.5 %)
- `semio-s-artifact-stdio-ifc4x3-mvd` (66.5 %, +16f/+163062B/+2836L, deps 1): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/👁️mvd/📦️packages/🦀️rust`
- `semio-s-artifact-stdio-ifc4x3-evaluator` (11.6 %, +5f/+97676B/+1915L, deps 1): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/⚖️validation/🧮️evaluator/📦️packages/🦀️rust`
- `semio-s-artifact-stdio-ifc4x3-rules` (7.4 %, +13f/+222661B/+2981L, deps 1): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/⚖️validation/📚️rules/📦️packages/🦀️rust`
- `semio-s-artifact-stdio-ifc4x3-exchange` (6.3 %, +7f/+60677B/+1071L, deps 2): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/🌉️exchange/📦️packages/🦀️rust`
- `semio-s-artifact-stdio-ifc-4x3` (3.8 %, +6f/+47796B/+610L, deps 4): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📦️packages/🦀️rust`
- `semio-s-artifact-stdio-ifc-4-model` (3.1 %, +8f/+51681B/+603L, deps 30): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust`

### C2 puzzle + layout artifacts (6 crates, worst 43.8 %)
- `semio-s-artifact-puzzle-2d-text-inverse` (43.8 %, +17f/+123707B/+1224L, deps 9): `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️text/↩️inverse/📦️packages/🦀️rust`
- `semio-s-artifact-layout-layout-editor` (25.6 %, +7f/+76740B/+1097L, deps 8): `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust`
- `semio-s-artifact-puzzle-2d-mutations` (19.3 %, +4f/+61195B/+816L, deps 16): `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/📦️packages/🦀️rust`
- `semio-s-artifact-layout-layout-editor-commands` (9.4 %, +3f/+6139B/+105L, deps 9): `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📦️packages/🦀️rust`
- `semio-s-artifact-layout-layout-engine-export` (4.5 %, +11f/+72788B/+743L, deps 5): `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/📦️packages/🦀️rust`
- `semio-s-artifact-puzzle-3d-editor` (0.8 %, +6f/+99585B/+1616L, deps 28): `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust`

### C3 fem + gis + small stdio/flow artifacts (8 crates, worst 33.9 %)
- `semio-s-artifact-fem-2d-editor-session` (33.9 %, +3f/+105401B/+1490L, deps 4): `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/📦️packages/🦀️rust`
- `semio-s-artifact-fem-3d-editor-visual-job` (12.1 %, +4f/+62053B/+848L, deps 4): `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🎞️visual-job/📦️packages/🦀️rust`
- `semio-s-artifact-fem-2d-editor` (5.2 %, +8f/+64748B/+968L, deps 5): `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust`
- `semio-s-artifact-stdio-bmp-mutations` (3.1 %, +3f/+12503B/+145L, deps 4): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust`
- `semio-s-artifact-flow-flow-mutations` (3.1 %, +3f/+15979B/+93L, deps 9): `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust`
- `semio-s-artifact-fem-3d-editor` (3.0 %, +5f/+62548B/+731L, deps 4): `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust`
- `semio-s-artifact-gis-gisterrain-editor` (2.4 %, +7f/+26210B/+861L, deps 1): `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust`
- `semio-s-artifact-stdio-xlsx-base-inferences` (0.0 %, +0f/+0B/+271L, deps 10): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📦️packages/🦀️rust`

### C4 pdf + norm artifacts (7 crates, worst 14.1 %)
- `semio-s-artifact-stdio-pdf-testkit` (14.1 %, +10f/+169866B/+2569L, deps 11): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🧪️testkit/📦️packages/🦀️rust`
- `semio-s-artifact-stdio-pdf-mut-family-11` (9.6 %, +18f/+15375B/+877L, deps 10): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🪄️replace-page/🧪️tests/🔬️unit/📦️packages/🦀️rust`
- `semio-s-artifact-norm-en1993-mut-general-materials` (6.2 %, +0f/+0B/+0L, deps 2): `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🪜️general-materials/📦️packages/🦀️rust`
- `semio-s-artifact-norm-en1993-editor` (3.1 %, +11f/+56990B/+946L, deps 5): `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust`
- `semio-s-artifact-stdio-pdf-xref-stream` (2.7 %, +9f/+34441B/+957L, deps 2): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🔗️xref/💧️stream/📦️packages/🦀️rust`
- `semio-s-plugin-norm-compliance` (2.2 %, +6f/+67537B/+1525L, deps 336): `✏️s/🔌️plugins/📕️norm/⚖️compliance/📦️packages/🦀️rust`
- `semio-s-artifact-stdio-pdf-graph-projection` (0.6 %, +7f/+22335B/+531L, deps 15): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🔎️graph-projection/📦️packages/🦀️rust`

### C5 framework value (6 crates, worst 24.4 %)
- `semio-framework-value-snapshot-read` (24.4 %, +12f/+99409B/+1130L, deps 50): `🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/📦️packages/🦀️rust`
- `semio-framework-value-retained-clone` (22.0 %, +13f/+109963B/+690L, deps 57): `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📦️packages/🦀️rust`
- `semio-framework-value-factory` (10.7 %, +9f/+113968B/+842L, deps 41): `🧰️framework/🔨️modules/🌱️value/♻️retirement/🏭️factory/📦️packages/🦀️rust`
- `semio-framework-value-native-encoding` (5.5 %, +7f/+80133B/+503L, deps 18): `🧰️framework/🔨️modules/🌱️value/🛫️encode/📦️packages/🦀️rust`
- `semio-framework-value-tests` (3.5 %, +20f/+268966B/+2897L, deps 0): `🧰️framework/🔨️modules/🌱️value/🧪️tests/🥣️companion/📦️packages/🦀️rust`
- `semio-framework-value-native-decoding` (0.6 %, +2f/+4915B/+72L, deps 29): `🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️packages/🦀️rust`

### C6 framework pack/io/replication/manifest (6 crates, worst 4.9 %)
- `semio-framework-pack-record-retained` (4.9 %, +4f/+98882B/+863L, deps 2): `🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/📦️packages/🦀️rust`
- `semio-framework-io-control` (2.6 %, +9f/+121502B/+666L, deps 24): `🧰️framework/🔨️modules/🚪️io/⏱️control/📦️packages/🦀️rust`
- `semio-framework-pack-record-encode-cursor` (1.3 %, +4f/+113665B/+904L, deps 2): `🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/📦️packages/🦀️rust`
- `semio-framework-manifest-app-surface` (0.9 %, +12f/+113253B/+1913L, deps 7): `🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/📦️packages/🦀️rust`
- `semio-framework-replication-mutation-messages` (0.4 %, +9f/+85317B/+762L, deps 4): `🧰️framework/🔨️modules/📡️replication/🎮️mutation/📨️messages/📦️packages/🦀️rust`
- `semio-framework-io-sqlite-snapshot` (0.2 %, +3f/+24898B/+113L, deps 25): `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/📦️packages/🦀️rust`

### C7 framework 3d (brep, mesh) (6 crates, worst 10.4 %)
- `semio-framework-3d-brep-intersect` (10.4 %, +4f/+25141B/+578L, deps 10): `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/✂️intersect/📦️packages/🦀️rust`
- `semio-framework-3d-brep-queries` (6.7 %, +6f/+37107B/+743L, deps 25): `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/📦️packages/🦀️rust`
- `semio-framework-3d-mesh-clipping` (5.8 %, +1f/+37244B/+662L, deps 1): `🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🛠️modeling/✂️clipping/📦️packages/🦀️rust`
- `semio-framework-3d-brep-engine` (5.5 %, +5f/+17050B/+233L, deps 76): `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/📦️packages/🦀️rust`
- `semio-framework-3d-brep-curve` (3.9 %, +5f/+54885B/+1123L, deps 45): `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/➰️curve/📦️packages/🦀️rust`
- `semio-framework-3d-mesh-document` (0.0 %, +13f/+70152B/+476L, deps 4): `🧰️framework/🔨️modules/🧊️3d/🥽️mesh/📄️document/📦️packages/🦀️rust`

### C8 os plugin runtime (8 crates, worst 20.4 %)
- `semio-plugin-declared-capture-tests` (20.4 %, +18f/+154930B/+988L, deps 0): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🧷️declared-capture/📦️packages/🦀️rust`
- `semio-plugin-reactor-lifecycle` (14.1 %, +7f/+47521B/+1071L, deps 47): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📨️pending/📦️packages/🦀️rust`
- `semio-plugin-guest-contract` (13.0 %, +8f/+85027B/+963L, deps 47): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/📦️packages/🦀️rust`
- `semio-plugin-interpreter-runtime` (7.4 %, +6f/+50322B/+831L, deps 33): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/📦️packages/🦀️rust`
- `semio-plugin-decl-views` (6.8 %, +5f/+27552B/+206L, deps 90): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/📦️packages/🦀️rust`
- `semio-os-mcp-plugin-runtime` (5.0 %, +6f/+35368B/+631L, deps 4): `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust`
- `semio-plugin-native-identity-tests` (1.8 %, +3f/+43363B/+516L, deps 0): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🌱️initialization/🧪️tests/🪟️native-window/📦️packages/🦀️rust`
- `semio-plugin-host-guest-runtime` (1.1 %, +1f/+3806B/+564L, deps 14): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🎭️guest-runtime/📦️packages/🦀️rust`

### C9 os core + repo tooling (7 crates, worst 13.7 %)
- `semio-framework-repo-cargo-unit-hashes` (13.7 %, +1f/+112929B/+1658L, deps 2): `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/📦️packages/🦀️rust`
- `semio-framework-replica-engine` (13.0 %, +3f/+88139B/+1470L, deps 4): `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/📦️packages/🦀️rust`
- `semio-os-store-sync-native` (8.3 %, +5f/+41247B/+769L, deps 2): `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust`
- `semio-framework-repo-test-runner` (5.0 %, +3f/+60232B/+1057L, deps 4): `🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust`
- `semio-os-inference` (2.9 %, +3f/+82090B/+1083L, deps 1): `🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust`
- `semio-os-run` (1.8 %, +1f/+77781B/+1204L, deps 2): `🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/📦️packages/🦀️rust`
- `semio-os-kernel` (0.5 %, +6f/+108537B/+427L, deps 3192): `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust`

### C10 ui + wgpu renderer (4 crates, worst 13.7 %)
- `semio-ui-retained-tree-tree` (13.7 %, +2f/+34868B/+936L, deps 2): `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/📦️packages/🦀️rust`
- `semio-renderer-wgpu-program-bridge` (11.8 %, +9f/+35174B/+680L, deps 31): `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/📦️packages/🦀️rust`
- `semio-ui-wgpu-layout` (8.5 %, +4f/+68442B/+1163L, deps 49): `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/📦️packages/🦀️rust`
- `semio-renderer-wgpu-icon-host` (1.6 %, +8f/+54197B/+1046L, deps 10): `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust`

Suggested lane order: C1, C2, C3 (largest excess, leaf artifacts, low dependents, safest); C5-C7 (framework, many dependents: compile-atomic, one crate at a time); C8-C10 (os/ui, heaviest builds, queue behind capacity). Splitting recipe that worked (SP2): move `#[cfg(test)]` modules into `🧪️tests/` files and, where the test closure still exceeds, into a companion crate re-exporting nothing; keep lib at its current path.

## Verified-by
- `repo cargo ... test --no-run -p semio-s-artifact-norm-en1993-mut-general-materials`: no refusal (killed in queue, exit 130). `bun 🗑️generated/bn3/early.ts <crate>`: REFUSED for test and check. `bun 🗑️generated/bn3/analyze.ts`: 64 crates measured.

## Not done
- Did not split anything, did not install, did not change the policy.
- The 95 near-limit crates (95-100 %) are not ranked here (not asked); same script with `frac>0.95` rows would produce them.
- Did not run the TS path end to end through an installed binary (not installed); native Rust verb has no boundary check (grep evidence only).
- Dependents counts are regex upper bounds, not cargo metadata.
