# DIN EN 16798-17 ductwork inspection gap — 2026-12-13

## Scope and evidence

[SmartLivingEPC D2.1, Table 17, PDF p. 95](https://www.smartlivingepc.eu/en/Project%20Results%20%20Documents/Deliverables/D2.1.pdf#page=95) reproduces the inspection-report item for ductwork state, integrity, cleanliness and observations and cites EN 16798-17 §§6.4.1.5 and 6.4.2.2. It marks Method 1 applicable and Method 2 not applicable. This public reproduction does not establish §6.4.2.7 as the citation for this item; verify the licensed standard before attributing that section. It also lists other separate items, including inlet/outlet cleanliness and noise. [CEN/TR 16798-18:2017 Table 6](https://theiteh.com/catalog/standards/cen/fecb1e13-74fd-4b26-95ef-2a32e3027ee9/cen-tr-16798-18-2017) gives supplementary inspection guidance, not an independently binding limit. Neither source supplies a numerical cleanliness threshold here.

## Existing owner

Paths below are relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any`.

* `🧬️schema/📸️snapshot/🦀️.rs`: `VentilationInspectionEvidence` holds optional `distribution_state`, `distribution_scope`, `distribution_findings`, and `distribution_reference`. The system also holds duct leakage class and measurement, which are a separate numerical pressure/leakage basis.
* `🧬️schema/💡️inferences/⚖️checks/🔎️part-17-inspection/🧾️report/🦀️.rs`: `distribution_complete` accepts any nonempty observation for a present distribution component, with scope and reference. `din16798-17.distribution-evidence.<id>` is a §1 general inspection-scope result; its explanation explicitly says cleanliness and complete inspection are not assessed. Its existing `distribution.tsv` fixture confirms a generic finding can be sufficient. Free text can mention ductwork but does not establish distinct condition, integrity and cleanliness observations. VE-28 is therefore not a complete Table 17 ductwork assessment.
* `🧭️spec-trace/🔣️.json`: VE-28 expressly describes general distribution/exhaust evidence and leaves the full inspection unverified. Separate inlet/outlet and leakage results do not prove duct interior cleanliness or visual integrity.

## Smallest complete prospective slice

Add a separately identified qualitative ductwork inspection record with explicit state, inspected accessible scope, condition, integrity observation, cleanliness observation and source reference. Preserve absent, unknown and inaccessible states and explicit partial drafts. For a present duct, all three findings, scope and reference should be present before reporting informational documented evidence. An explicit absence needs its reason and reference; inaccessible and unknown cannot become a positive finding. Report only the recorded scope, without inferring cleanliness or tightness of concealed ductwork or assigning a pass/fail limit. Do not equate this evidence with a numerical leakage test. Method 1 is supported by the reproduced table; Method 2 should omit the specific result while retaining input, and an unresolved method should remain unverified. System-type restrictions require separate source confirmation; do not infer them from the table alone.

## Minimal verification plan

1. Language-neutral cases: complete present record, each missing finding, missing scope/reference, documented absence, inaccessible, unknown, unknown method, and Method 2 with retained data. Record adverse observations as information rather than an invented fail; ensure absence and inaccessible are not interpreted as defects.
2. Independent schema validator tests and SQLite roundtrips preserve null, empty and partial values, including exact field names and all three findings. Exercise native mutation apply/clear and retained serialization.
3. Native report tests assert distinct stable identity and both methods, while VE-28 and leakage and inlet/outlet results remain independent. Exercise localized EN/DE controls from initially empty fields, switching methods without data loss.

This is a read-only source audit; no runtime source or test was changed and no native build was run. Inspection performed with light repository wrapper runs `20261213T065546274Z-41697-c0spnj` and `20261213T065553189Z-41843-hadb6e`.

## Implementation and verification

VE-42 implements a separate Method 1 result and nullable state, scope, condition, integrity, cleanliness and reference fields. The generic Properties route exposes all six and hides the group under Method 2 while retaining its values. Bilingual hosted coverage is staged in `🧪️tests/🛣️browser-routes/🧪️tests/🟦️hourly.ts`; the actual hosted route has not been run. The independent SQLite and schema suite passes with VE-42 and VE-43: 49 tests and 292 assertions, run `20261213T070539451Z-76636-vp9b6d`. The all-family trace verifier passes DIN16798 43 rows in run `20261213T070539446Z-76638-hirdc9`. The hosted route transpiles in `20261213T070730423Z-80555-0obzev`; its static inspection overview test passes in `20261213T070730423Z-80556-wqu4wl`. Native report tests are staged but not executed; a rustfmt attempt was cancelled while the wrapper waited for host capacity.

## Native and Properties review

The model appends all ten VE-42/43 optional members after the existing inspection members. The retained admission dispatches matching indices 62–71 and validates both state choices; the native SQLite writer, row/size bounds and rehydration include the same keys. Both editor groups use `InspectionScope::MethodOne`; projection supplies a null leaf when a field is initially absent and excludes group members from the ungrouped record section, so Method 2 hides rather than duplicates them. The mutation resolver accepts null, empty text and the four valid state strings. Native and hosted execution remain pending; this is static source review, not a compilation or mounted proof.
