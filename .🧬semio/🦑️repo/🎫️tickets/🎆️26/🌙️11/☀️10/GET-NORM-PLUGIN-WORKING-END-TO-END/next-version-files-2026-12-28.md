# 📋️ Files of EN 1993 and EN 1998 for the next version

Copied from the final messages of the two sessions, 28 December. Checksums: first characters of SHA-256.

## EN 1993

The texts of EN 1993 no longer show internal field names, in checks, remedies, drawings, undo steps and editor labels. This is in live but not compiled and no Rust test has run. All Rust files parse, and the changed Python oracle passes its replay of the zero-note and stand-in vectors.

**What reads differently now**
- **Missing entries:** "Not calculated, because this is not entered: buckling length L_cr,y. …"
- **Links that point nowhere:** "Section of the member: choose one of the existing entries." This replaces "Set Member sectionId to …".
- **Impossible entries:** the row id stands in brackets instead of the path `sections[id=…].tf`.
- **Zero actions:** the notes use M_y or V_z instead of `my` or `vz`.
- **Our own routine names** (such as `analyse_section`) are gone too.
- **Editor and undo steps:** two labels listed stored choices, for example "Kind (NodalForce | …)". They are now "Kind of action" and "Basis of the member forces".

Fields are named with the wording the checks already used. Only the table names are tied to the editor's labels by a law. Numbers and reasons are unchanged.

**Laws**
- `no_text_of_a_check_names_an_internal_field` reads the stored documents, the showcase, missing links, a doubled id and the refused outlines.
- The existing law on senseless values now also looks for internal names, with every number set to 0, −1 and 1e6.
- `no_text_of_a_drawing_names_an_internal_field` does the same for the full showcase in the scene.

**Not changed**
- The coverage tables in the catalogue panel still show table names and program paths. Those columns belong to the shared app surface.
- The viewer's command description lists its action names, because connected programs must send exactly those.

**Files, sha256 first 12.** This list replaces my earlier ones; please take all 36 files together.

Below `🧬️schema/💡️inferences/⚖️checks`:

| File | Crate | sha256 |
|---|---|---|
| `🗃️section-analysis/🦀️.rs` (mesh) | checks-core | 1d1d3b840f08 |
| `🔗️special-checks/📐️parametric-checks/🦀️.rs` (mesh) | checks-special-frames | b50a39757faf |
| `🔗️special-checks/🪜️built-up-checks/🦀️.rs` (mesh) | checks-special-frames | 94a566152f20 |
| `🔗️special-checks/🥫️thin-walled-section-checks/🦀️.rs` | checks-special-frames | cf0bab1ac2fe |
| `🔗️special-checks/🧷️restraint-checks/🦀️.rs` | checks-special-frames | 745aad75ca32 |
| `🔗️special-checks/🪛️fastener-checks/🦀️.rs` | checks-special-frames | 40defc8df1f5 |
| `🔗️special-checks/🔭️special-parts-checks/🦀️.rs` | checks-special-parts | 5b07085ec08d |
| `🧩️stand-ins/🦀️.rs` | checks-core | e1b1625c65a1 |
| `🧯️senseless-values/🦀️.rs` | checks-core | a70caaea4670 |
| `🧰️structure-helpers/🦀️.rs` | checks-domain | f5cdc331da82 |
| `🕳️forgotten-entries/🦀️.rs` | checks-domain | dda646996384 |
| `🚫️input-domain/🦀️.rs` | checks-domain | ac68cb6c5096 |
| `📏️input-bounds/🦀️.rs` | checks-domain | cd1354b68279 |
| `🧱️member-checks/🦀️.rs` | checks | e8bee13b5ebc |
| `🧪️tests/🔕️zero-notes/🔣️.json` | checks-laws | c255ec11fb7f |
| `🧪️tests/🔕️zero-notes/🦀️.rs` | checks-laws | 065f16b50d23 |
| `🧪️tests/🔢️decimal-signs/🔣️.json` | checks-laws | e9a99f0502eb |
| `🧪️tests/🔢️decimal-signs/🦀️.rs` | checks-laws | 91166ce3cf24 |
| `🧪️tests/🔭️special-wiring/🦀️.rs` | checks-laws | d714d6b8f741 |
| `🧪️tests/🚫️input-domain/🦀️.rs` | checks-laws | 7e5fe174a75d |
| `🧪️tests/🛟️unsafe-side/🦀️.rs` | checks-laws | 028040be3597 |
| `🧪️tests/🧩️stand-ins/🔣️.json` | checks-laws | ec35e0eb0e4f |
| `🧪️tests/🧩️stand-ins/🦀️.rs` | checks-laws | 64a3fd18a5c6 |
| `🧪️tests/🧯️senseless-values/🦀️.rs` | checks-laws | 015873553f71 |

Below `🪆️subsets/✳️any`:

| File | Crate | sha256 |
|---|---|---|
| `🎬️scene/📈️design-diagrams/🦀️.rs` | scene-diagrams | 95d4baf0913d |
| `🎬️scene/🧪️tests/🔬️unit/🦀️.rs` | scene (tests) | 12ef1560dfb2 |
| `✏️editor/🏷️field-meta/🦀️.rs` | editor-field-meta | fc760e82229f |
| `✏️editor/🧪️tests/🔬️unit/🦀️.rs` | editor-tests | e032a2e760c5 |
| `🧬️schema/📸️snapshot/🔣️.json` | embedded by the editor | 7a49b32aafae |
| `🧬️schema/🧬️mutations/🌍️change-annex/🦀️.rs` | mut-general | 0195a7cefb57 |
| `🧬️schema/🧬️mutations/📏️change-frame-action-kind/🦀️.rs` | mut-member-warping | 15f6a08a4f75 |
| `🧬️schema/🧬️mutations/📏️change-frame-member-basis-basis/🦀️.rs` | mut-member-warping | a37ed24ca96d |
| `🧬️schema/🧬️mutations/📐️change-section-fabrication/🦀️.rs` | mut-section | fa2ad4996dd4 |
| `🧭️spec-trace/🦀️.rs` | spec-trace | 09b98fa9a52e |
| `🧭️spec-trace/🔣️.json` | twin of the spec-trace table | 8618461eac2b |
| `🔮️oracles/🚦️check-outcome/🕳️forgotten/🐍️.py` | none (oracle) | 840b421b1c96 |

No build, no downloads. The report has a new last section on this.

## EN 1998

**EN 1998 is done in live. No text of a check, remedy or drawing should name an internal field any more.** It isn't type checked or run; `rustfmt` parses all changed Rust files. I changed no status, number, id or path. The scene code is also unchanged, so I expect no golden changes.

**What changed**
- **Missing entries:** the row from the browser round now says "Missing input: section class of the steel member", without the field name. All rows for missing entries use the same function, so this holds for every one.
- **Entries out of range:** "Storey height (bldg-office, s1) = -3 is not allowed" instead of "heightM = -3". The names come from a new table of the 393 editor labels.
- **Other rows:** duplicate ids, missing links, stated zeros, period, regularity, `q_max`, supported building, tie beam, slope layer and pier base now use words. For example, `t1Method=ct` became "from the coefficient C_t".
- **Editor labels:** three are reworded, for example "Stiffness basis (declared or computed)". The matching undo step is too.

**Laws**
- **New:** `no_text_of_a_check_names_an_internal_field` covers 20 documents, including missing links, doubled ids and senseless numbers.
- **New:** `the_names_of_the_checks_are_the_labels_of_the_editor` keeps the table equal to the editor.
- **Extended:** the scene's text law now also refuses field names.
- **Adapted:** the existing tests that quoted field names. Fixtures and oracle quote none of these texts.

**Kept, as in EN 1993:** the viewport command for connected programs lists its action names, and the coverage table in the catalogue panel still names program functions.

**Files and checksums** (first 16 characters of SHA-256, under `🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any`)

```text
12da099faaa11e71  🧬️schema/🕳️inputs/🏷️names/🦀️.rs   (new)
f5e929111dfccec5  🧬️schema/🕳️inputs/🦀️.rs
71b88ccad93625a6  🧬️schema/🕳️inputs/📏️bounds/🦀️.rs
7b26722aed59f396  🧬️schema/🕳️inputs/🎚️model-range/🦀️.rs
c454b65f173466c3  🧬️schema/🌉️structure-checks/🪨️pier-base/🦀️.rs
5d6d70ecaacb9c38  🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs
93d5998224ebd4d7  🧬️schema/💡️inferences/🏚️assessment-checks/🦀️.rs
ca33a405b9802f56  🧬️schema/💡️inferences/🪨️part-details/🦀️.rs
15b3a12463c2f11a  🧬️schema/💡️inferences/🌍️full-seismic-check/🦀️.rs
c41d083a354447d6  🧬️schema/💡️inferences/🌍️full-seismic-check/🏢️building-regularity-and-base-shear-checks/🦀️.rs
ed53dbeb82270688  🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🦀️.rs
e31642f1250daf44  🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🏬️storey-forces-and-drift/🦀️.rs
dec58b10d3cf888e  🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs
23dbcb19f4a8aba9  🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🧭️direction-and-base-shear/🦀️.rs
b955eda9de6e7d32  🧬️schema/🧬️mutations/✏️change-pier-stiffness-basis/🦀️.rs
8b5f686a2bbb9b27  ✏️editor/🏷️field-meta/🦀️.rs
6c6d1fae436c7895  🧭️spec-trace/🦀️.rs
46ca6f65c928a469  🧭️spec-trace/🔣️.json
6d0eba6b02ad7029  🧬️schema/🧪️tests/⚖️compliance/🦀️.rs
2ca68221e41c42b4  🧬️schema/🧪️tests/🎚️model-range/🦀️.rs
921523cf85bb71e6  🧬️schema/🧪️tests/🏗️structures/🦀️.rs
a3b8f28a6e25ad67  🎬️scene/🧪️tests/🔬️unit/🦀️.rs
```

**When copying to frozen:** these files also differ there but are not from this change, so leave them out: `✏️editor/🦀️.rs`, `👁️viewer/🦀️.rs`, the viewer's viewport window, `🚪️io/🦀️.rs`, `🧬️schema/💡️inferences/🦀️.rs`, and four `Cargo.toml` files (`🚪️io`, `🧬️schema/💡️inferences`, worked examples, `🧭️spec-trace`). In live, `🧭️spec-trace` is a crate of its own; in frozen it's still part of the inferences.

**Crates to repeat** (all `semio-s-artifact-norm-en1998…`)
- **Changed:** `-schema`, `-structure-checks`, `-inferences-details`, `-inferences-structural`, `-inferences`, `-spec-trace` (live only), `-mutations`, `-editor`, `-viewer`
- **Tests:** the main library and `-scene`

**Shared code, for you:** `fault_copy` in `⚖️compliance/0️⃣️stated-zeros/🦀️.rs` writes the document path into its text. EN 1998 now replaces it with the label. DIN 18599 and VDI 3805 use the same function and probably still show the path; I only saw the calls there.

The report has a new section, "No internal field names in the texts, 28 December".
