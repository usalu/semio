# Truncated classes and empty lists in the norms, 2026-12-23

Read-only reading of live; nothing was run or changed. Paths are below `✏️s/🔌️plugins/📕️norm`; `<x>` is `🗿️artifacts/<x>/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema`. Line numbers are those of 2026-12-23.

## Cause shared by the design cases

`⚖️compliance/🧰️design-case/🦀️.rs` `issues()` (line 338) checks range, needed and choice only. No `InputSpec` says that a number must be whole, so a fraction in a count or class input reaches the evaluator unless the norm refuses it itself. Proposed fix once, in shared code: a `whole()` flag on `InputSpec`, refused in `issues()` with the field, and set on every class and count row.

## (1) A fraction is cut or rounded to a class or count

Favourable first.

| Norm | File:line | What is calculated | Effect |
| --- | --- | --- | --- |
| en1995 | `<en1995>/⚖️kernel/🧱️cross-sections/🦀️.rs:36,57`, `📇️catalogue/🦀️.rs:438`, `🛋️serviceability/🦀️.rs:108`, `🔩️connections/🦀️.rs:235` | design case `sc` (range 1..3) `as u8`: 2.9 is service class 2, 1.9 is class 1 | favourable: larger k_mod, smaller k_def |
| en1992 | `<en1992>/💡️inferences/⚖️checks/🧱️materials-and-time/🦀️.rs:398` | `structural_class` (1..6) `as u32`: 4.9 is S4 | favourable: smaller c_min,dur |
| en1992 | `<en1992>/💡️inferences/⚖️checks/🌉️bridges-and-liquid/🦀️.rs:85` | tightness `class` (0..3) `as u32` | favourable: less strict class |
| en1992 | `<en1992>/💡️inferences/⚖️checks/🧵️prestress-and-fatigue/🦀️.rs:74` | `relax_class` (1..3) `as u32`: 2.9 is class 2 | favourable for 2.9 (smaller loss than class 3) |
| en1994 | `<en1994>/💡️inferences/⚖️checks/📇️catalogue/🧮️evaluators/🦀️.rs:367` | studs per rib `n_r` (1..2) `.round()`: 1.4 is 1 stud | favourable for 1.4 (larger k_t) |
| en1998 | `<en1998>/🌉️structure-checks/🌉️bridge-action/🦀️.rs:20-28`, `<en1998>/📐️formulas/🦀️.rs:1102` | document field `bridges[].importanceClass` (number) `.round().clamp(1,3)`: 2.4 is class II, 7 is class III; only values below 1 are refused | favourable when rounded down: smaller γ_I |
| iso16757 | `<iso16757>/💡️inferences/⚖️checks/📚️part4/🦀️.rs:755,769`, `📈️part1/🧩️variants-accessories-and-indexes/🦀️.rs:380` | decimal values `as i64` become match and search tokens: 2.9 is "2" | likely favourable: 2.9 can match the listed value 2 |
| en1993 | `<en1993>/💡️inferences/⚖️checks/🧮️clauses/🔩️joints/🦀️.rs:37` | bolt diameter `d.round()` picks the thread stress area: 15.6 mm takes M16 (157 mm²) | favourable when rounded up (a size, not a count) |
| en1995 | `<en1995>/⚖️kernel/🔥️fire/🦀️.rs:224,363`, `🧩️components/🦀️.rs:348` | `n_layers as usize`: 5.9 is 5 layers | wrong section, direction depends on the layer lost |
| shared | `📇️registry/🧬️contract/🖥️app-surface/✏️edit-rules/🎮️commands/🦀️.rs:239` `coerce_like` (and the remedy values near 134, 140) | a number typed into an integer field of a document is rounded: 2.9 is stored as 3 | can be favourable (more studs or bars than entered) |

Already refused or not reachable: en1990 (`fract()` in the catalogue), en1991 (guarded), en1996 (`WHOLE_INPUTS`, seven counts), en1997 (whole gates), vdi3805 (integer parse refuses), din16798 edit rules, shared command arguments (`whole_arg`), document fields typed as integer in the schema. No input cast found in din4108, din18599, din16798, en1999.

## (2) An empty list counts as 0 and the row passes

| Norm | File:line | What is calculated | Effect |
| --- | --- | --- | --- |
| en1995 | `<en1995>/⚖️timber/🏗️structure-and-members/🦀️.rs:241-272`, `⚖️timber/🕳️input-gaps/🦀️.rs:105`, `⚖️timber/🧮️load-combinations/🦀️.rs:546` | a member with no action: the combinations hold the self weight only, `w_inst,Q` and the other rows are calculated and compared; no row names the missing actions, only an Info note says that the self weight is added (structure-and-members:226; connections do demand actions, input-gaps:208) | favourable: passes without any load |

Checked and safe (refused, or the row stays open): en1990 (catalogue:104), en1992 members (`check_unread_actions`, `all()` over no action gives the no-load row), en1993, en1994 beams (`member.variable`), en1996, en1997 footings, din4108 (elements-none row), din18599 residential transmission (positive area required), en1999 members (`push_missing_actions`), vdi3805 (empty catalogue), design-case series (`None` when empty). No schema `minItems` guards any of these lists. Not certain, not sent: en1999 section without plate elements falls to `SectionClass::Class1` (`💡️inferences/⚖️checks/📏️parts/🔩️alloys-and-sections/🦀️.rs:247`) for shapes that need no named element; din18599 non-residential transmission with no element was not traced to its row.

## Proof of the two searches on the old EN 1990

- Casts: the search on git HEAD finds `as u8` on `rc` and `category` in the catalogue (lines 55, 263, 286, 303, 753), all now refused in live.
- Empty lists: the text-list search on git HEAD finds `Action::parse_list` (line 105) returning a list with no refusal of the empty one (E90.15/16/19/26 gave E_d = 0). The search over snapshot list fields alone does not find it, so both were used.

## Limits

Static text search plus reading of the hits; no evaluator was run. Aggregations over lists reached through a local variable or a helper can be missed.
