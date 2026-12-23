# Lane conditions (rule editor and condition editing)

State: done, Rust not compiled. `S`, `E` as in the plan.

## Inspector: already mounted in `E/📌️panels/🔍️inspection/🦀️.rs` for question and page
`visibility::section(panel, windows, &steps, ConditionTarget::{Question|Step}(id), view)?` (module `E/📌️panels/🔍️inspection/🫥️visibility`).

## Editing API (`E/❓️questions/🫥️visibility`, `crate::editor::forms::questions::visibility`)
```rust
pub enum ConditionTarget<'a> { Question(&'a str), Step(&'a str) }
pub fn earlier_questions<'a>(steps: &'a [FormStep], target: ConditionTarget<'_>) -> Vec<&'a FormQuestion>;
pub fn patch_condition(steps: &[FormStep], target: ConditionTarget<'_>, path: &str, action: &str, value: &Value) -> Result<Option<FormExpr>, String>;
pub fn condition_issues(steps: &[FormStep], target: ConditionTarget<'_>) -> Vec<ConditionIssue>; // { path, code, question }
pub fn condition_sentence(steps: &[FormStep], condition: Option<&FormExpr>, german: bool) -> String;
pub fn renamed_option_conditions(steps: &[FormStep], question_id: &str, old: &str, new: &str) -> Vec<(ConditionTarget, FormExpr)>;
```
Actions: `add addGroup remove mode question operator value repair clear`; path is `""` (root) or child indexes `0/1`.
Transport: `patchQuestions` field `condition.<action>`, `paramKey` = path; `patchStep` field `condition.<action>:<path>`, `value` = text.
Issue codes: `missing-question later-question operator-mismatch value-mismatch missing-option unsupported`.
TypeScript twin: `conditionRule`, `conditionSources`, `patchCondition`, `conditionIssues`, `conditionSentence`, `renamedOptionConditions` from `E/❓️questions/🫥️visibility/🟦️.ts`.

## Done
- Rule tree, operators per kind, any/all nesting, sentences (en/de), diagnostics, repair, option-rename rewrite: Rust and TypeScript.
- Commands: `patchQuestions`/`patchStep` condition edits; `patchQuestionOptions` rename rewrites dependent rules in the same edit.
- Deleted or moved questions and removed choices are flagged by `condition_issues` (no extra mutation, same undo step).
- Inspector section for question and page; terminology en/de; shared vectors replaced; `tests-3` mirror re-exports `visibility`.

## Ran
- `conditions.test.ts` (rule edits, issues, sentences, meanings, renames; Ajv + fast-json-patch): 1 pass, 0 fail.
- `tsc --strict --noEmit` on `conditions.test.ts` and its imports: exit 0.
- `🧬️schema/🧪️tests/🪶️consumers`: stops after 2 tests on `Cannot find module '@semio-tech/forms-js'` (not from this lane).
- Rust: not compiled (round stopped for finish mode).

## Open
- Compile and run Rust: crates `semio-s-artifact-forms-forms-{diff,commands,tests-3,schema}`; vectors run in `-schema`.
- Browser check of the inspector section (keyboard, screen reader, node budget with many rules).

