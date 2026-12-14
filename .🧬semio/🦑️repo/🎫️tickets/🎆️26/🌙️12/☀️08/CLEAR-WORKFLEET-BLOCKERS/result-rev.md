# result-rev (12/12 06:35)

## Scan
- `stl-tools/rev-scan.py`: 3 commits on HEAD since 12/09 (2dab52f, 0aa7575, 31ba7e9; branch is `ueli/wip`, no `main`). 28197 paths changed; 1275 historic-revert hits (A->B->A), 1051+ already healed by BOW/PBR/TS2/coordinator (work tree no longer A, e.g. spec-trace rs). 218 still equal A in the work tree.
- Dropped from the 218: 1 junk path `,`, 11 where B is a delete (resurrection, not newer work).

## Restored: 135 (see rev-actions.md)
Rule: B has identifiers missing in A that other files reference, no A-only identifier referenced elsewhere, work file re-hashed equal to A immediately before write. Mostly 05:26 commit 31ba7e9: norm plugin schema snapshot/diff/mutations/io snapshot artifacts, mutation fixtures, staffage .feature tests, unit tests.

## Ambiguous, untouched: 71
| path | A | B | why |
|---|---|---|---|
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾outline/🦀️.rs` | 48d338c9 | 00fa1011 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏭️mutate-vdi3805-1/🥒️.feature` | 4a7eafc3 | 9bb9989b | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🎬️demo/🦀️.rs` | 9455bc0d | 324e6727 | no B-only symbol referenced elsewhere (1 B-only tokens); A-only symbols still referenced elsewhere: Conforming,Konformer,conforming |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json` | 4a157596 | 93d5b3b5 | A-only symbols still referenced elsewhere: function_id,geometry_id,output_column,rotation_deg,target_id |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts` | 38de6b48 | 53fcc483 | A-only symbols still referenced elsewhere: function_id,geometry_id,output_column,rotation_deg,target_id |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🔩️mutate-en1993-1/🐍️.py` | d04658f3 | f0869114 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🔩️mutate-en1993-1/🦀️.rs` | 91913f58 | 3537dc94 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️compliance-report/🦀️.rs` | 003df430 | fbba75e0 | A-only symbols still referenced elsewhere: remedy_law_n50_fixes_airtightness |
| `🧰️framework/🛍️products/🎤️presentation/README.md` | 8fe8c7a4 | 2241da86 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio` | f435ead4 | 0cb1c02f | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio` | 4f0dffb9 | aa435cd4 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs` | dee3fd3b | 7cb72116 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📣️set-transaction/🦀️.rs` | 954cdce8 | 0671f831 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts` | dbc4c53c | 7c0c3463 | no B-only symbol referenced elsewhere (0 B-only tokens); A-only symbols still referenced elsewhere: DigestMemoV1,FileIdentityV1,digestMemoV1,identityOf,memoizedPhysicalFilesV1,otherwise |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🎛️semantic.json` | 5c43d178 | 7e26c388 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🦀️.rs` | 60c96d13 | 4cb4db4c | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧪️tests/🔬️assets/🦀️.rs` | b69d0d47 | edf128cc | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🧰️structure-helpers/🦀️.rs` | b8cd24aa | e5f6effd | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `🧰️framework/🔨️modules/🔲️pixels/🧪️tests/🥣️companion/🦀️.rs` | 3e6a12b6 | 6a951ea7 | no B-only symbol referenced elsewhere (1 B-only tokens) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/🧭️io-mechanism/🦀️.rs` | 9c03af45 | d20c198c | A-only symbols still referenced elsewhere: fn_addr_eq |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/📦️package-projection-contracts/🟦️.ts` | 1e997c99 | a494ec96 | no B-only symbol referenced elsewhere (1 B-only tokens) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/⚗️audit-generator-contracts/🟦️.ts` | 8f65c8fc | 17df0d07 | no B-only symbol referenced elsewhere (1 B-only tokens) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/🟦️.ts` | edb97080 | 241515cc | no B-only symbol referenced elsewhere (2 B-only tokens) |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/⚖️equilibrium/🥒️.feature` | 0f5879b9 | c9f80cc2 | A-only symbols still referenced elsewhere: Examples,generated,structure |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/〰️path-flattening/🥒️.feature` | e254b29f | ef8b8d46 | A-only symbols still referenced elsewhere: Relative,evaluation |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🌉️simply-supported/🥒️.feature` | ab70e758 | 3a5db718 | A-only symbols still referenced elsewhere: Reactions,fixtures |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🌡️blackbody-exchange/🥒️.feature` | 1f93ceb2 | 6a358eb8 | A-only symbols still referenced elsewhere: Examples,geometry,horizontal,vertical |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🎞️clip-sampling/🥒️.feature` | 38db5003 | 73ec92b9 | A-only symbols still referenced elsewhere: animation,override |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🏗️cantilever/🥒️.feature` | db6bb3f3 | d4b21188 | A-only symbols still referenced elsewhere: agnostic,language,reported,specification |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/💧️vapour-pressure/🥒️.feature` | 65af6679 | c16986d9 | A-only symbols still referenced elsewhere: Alduchov,Eskridge,Examples,coefficients |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/📕️pdf-reopen/🥒️.feature` | 765096c6 | 9c2cbd17 | A-only symbols still referenced elsewhere: rendered |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🦴️forward-kinematics/🥒️.feature` | ceb153be | 2b57bd62 | A-only symbols still referenced elsewhere: compares |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🦶️centre-of-pressure/🥒️.feature` | 4e192512 | dacc0dd1 | A-only symbols still referenced elsewhere: agnostic,fixtures,language,specification |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧍️two-foot-stance/🥒️.feature` | 5445e17b | a6c336b3 | A-only symbols still referenced elsewhere: agnostic,downward,fixtures,horizontal,language,specification |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🪢️tied-canopy/🥒️.feature` | 0514c1bd | bdcabaa9 | A-only symbols still referenced elsewhere: agnostic,fixtures,language,specification |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/☁️condensation/🥒️.feature` | a23ba4dd | 9e3e32d6 | A-only symbols still referenced elsewhere: Conservation,Examples |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/♾️physical-invariance/🥒️.feature` | 8fc39140 | 42c423fe | A-only symbols still referenced elsewhere: depicted,irrelevant |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🌀️parcel-jet/🥒️.feature` | 8755c111 | 2f34994d | A-only symbols still referenced elsewhere: Examples |
| `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🧾️panels/🔎️inspection/🦀️.rs` | 668a525f | 65a111fe | no B-only symbol referenced elsewhere (0 B-only tokens); A-only symbols still referenced elsewhere: outliner_selection_tests |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📜️ndp-tables/🦀️.rs` | 921670fd | fffba843 | A-only symbols still referenced elsewhere: combined |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🧮️combination-generator/🦀️.rs` | d2810fb8 | 347a6580 | A-only symbols still referenced elsewhere: registry,simultaneous,wind_thermal |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📇️catalogue/🏛️foundations/🦀️.rs` | 096d7988 | a45e0ad9 | A-only symbols still referenced elsewhere: Ausmitte,Eccentricity,Kernellipse,eccentricity_ellipse |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/axial-member-fail/🔣️.json` | 1f83a544 | cd00ce32 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/class1-beam-column-fail/🔣️.json` | e2ba10eb | caa8b0ae | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/class1-beam-column/🔣️.json` | ed2aff77 | ff3f9a64 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/class4-beam-column-fail/🔣️.json` | 63d42f2e | 4e2acd55 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/class4-beam-column/🔣️.json` | 58cceab3 | acea38e5 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/class4-beam-fail/🔣️.json` | 68dbfbcd | 53e8e970 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/class4-beam/🔣️.json` | fd60da92 | a5a5d06c | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/joint-bolt-fail/🔣️.json` | bc234352 | d2f43ce6 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/joint-slip-weld/🔣️.json` | fdc37009 | 8d3ae727 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/shear-member-fail/🔣️.json` | 774b7100 | 562c4e5e | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/shear-y-member-fail/🔣️.json` | 7d5498ce | 5c51eaba | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/shear-y-member/🔣️.json` | fffc5042 | b401761f | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/tension-member-fail/🔣️.json` | 71550a20 | 340a2043 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/tension-member/🔣️.json` | 5602caa2 | a847a063 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🪜️general-materials/📦️packages/🦀️rust/Cargo.toml` | f7da9b38 | 0c8b6581 | no B-only symbol referenced elsewhere (0 B-only tokens) |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🌤️reference-environment/🥒️.feature` | b426a147 | 4d3618f0 | A-only symbols still referenced elsewhere: offending,refusals |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🏗️rigid-trees-3d/🥒️.feature` | 65fdf8f6 | 5639c681 | A-only symbols still referenced elsewhere: Reactions |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/📐️dimension-clearance/🥒️.feature` | 14dd5ccb | 55b4b5c3 | A-only symbols still referenced elsewhere: bounding |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/📑️multiview-sheet/🥒️.feature` | cd29b266 | 5aa92383 | A-only symbols still referenced elsewhere: Examples,description |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🙈️visible-feature/🥒️.feature` | de0781c1 | c0fa76a4 | A-only symbols still referenced elsewhere: coincident,tolerance |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🚀️export-performance/🥒️.feature` | 6dadfffd | 37094259 | A-only symbols still referenced elsewhere: corrected,regenerated |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🚰️hydronic-coupling/🥒️.feature` | a7353ad7 | 173545b5 | A-only symbols still referenced elsewhere: Examples |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🛋️pmv-comfort/🥒️.feature` | dd8cec8b | 44a48583 | A-only symbols still referenced elsewhere: Examples |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️axial-twist/🥒️.feature` | 006ffba1 | 48f91fba | A-only symbols still referenced elsewhere: authored,direction,extruded,outwards,rectangle,revolved |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️lateral-spread/🥒️.feature` | 14f0f184 | fbbd1bcd | A-only symbols still referenced elsewhere: Children,displacements,recomputes,transition,unchanged |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️member-solid/🥒️.feature` | e05f9990 | 12d555b4 | A-only symbols still referenced elsewhere: shoulder |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧍️front-projection/🥒️.feature` | 23d716de | 0c806f43 | A-only symbols still referenced elsewhere: overhang,temperature,vertical |
| `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🫕️phase-change/🥒️.feature` | 7ba2f2a6 | f9fb0e84 | A-only symbols still referenced elsewhere: Constants,Examples,agnostic,language,specification |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🏠️native/🗂️origin-registry.rs` | f0e268b8 | d6632f2c | no B-only symbol referenced elsewhere (0 B-only tokens); A-only symbols still referenced elsewhere: GuestRelayNativeCustody,GuestRelayNativeResolver,fn_addr_eq |

## Resurrections (B was a delete; not touched)
- `,` (31ba7e90684)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🏛️bestest-600ff/🟦️.ts` (31ba7e90684)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🏛️bestest-600ff/🦀️.rs` (31ba7e90684)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🏛️bestest-600ff/🧪️tests/🧩️example/🟦️.ts` (31ba7e90684)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🏛️bestest-600ff/🧪️tests/🧩️example/🦀️.rs` (31ba7e90684)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🏛️bestest-900ff/🟦️.ts` (31ba7e90684)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🏛️bestest-900ff/🦀️.rs` (31ba7e90684)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🏛️bestest-900ff/🧪️tests/🧩️example/🟦️.ts` (31ba7e90684)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🏛️bestest-900ff/🧪️tests/🧩️example/🦀️.rs` (31ba7e90684)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏛️bestest-600ff/🗣️.dsl.semio` (0aa75758822)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏛️bestest-900ff/🗣️.dsl.semio` (0aa75758822)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🪤️deletion-guard/🧪️tests/🌪️scenarios.ts` (31ba7e90684)

Note: git stores these paths percent-encoded; the work tree uses decoded names. Verification of compile/tests was not run.
