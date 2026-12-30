# EN 1991: refusal texts for the typed `Refusal { code, fields, en, de }` (23 December)

Drafts only, nothing here is installed. Format, constructors and placeholders: `refusal-type-guide-2026-12-23.md`. The same rows are in `en1991-refusal-texts.json`. Both files are written by `en1991-refusal-texts.py` from the code and the input vocabulary; do not edit them by hand (this introduction is `en1991-refusal-head.md`). Paths are below `🧬️schema/💡️inferences/⚖️checks`, lines as in live on 23 December, 17:40.

DRAFTS drafts for TEXTS texts at PLACES places. One more place, `format!("{} (EN 1991-1-4, {})", …)` in E14.08, only adds to `missing` and is covered by the roof table draft.

- **script:** `rustB-refusal-apply.py` writes the sentence. Where "how" names a constructor, the constructor gives the same sentence and is shorter.
- **by hand (BYHAND texts):** a text that covers several inputs, a value that is not bound, a limit that must come from a constant, or a `format!` with arguments. In the JSON these have an empty `sites` and their places in `handSites`, so the script leaves them alone. All other rows have the form of `en1998-refusal-texts.json`; `call`, `entries` and `note` are extra.

Every refusal keeps the case open. Four are marked **not applicable**. One, a roof shape without its own table (E14.08), is marked **unconfirmed**: open too, but the advice is to verify the part separately (`Refusal::unconfirmed`). The constructors are those of the type in live since 17:25.

## Before the rows

- **Signatures:** the alias `R` in `📇️catalogue/🦀️.rs` becomes `Result<Vec<Outcome>, Refusal>` and covers all evaluators; 20 lines name `Result<…, String>` directly.
- **Call site:** one, `evaluate_case` in `📇️catalogue/🦀️.rs:148`: `Err(refusal) => vec![refusal.row::<En1991Cases>(base(…).ndps(&read), e.id, Some(&case.id))]`.
- **Helpers:** `Case::non_negative(key)` next to `Case::pos` replaces the copies in the rail, silo, tank, fatigue and crane files.
- **Split conditions:** `en1991-refusal-sites.patch` (sha256 `22aae14f84e7…`) has the split conditions and a test with 17 refusals as code that was never compiled, still with strings. It was in live for a few minutes on 23 December and was taken out again; it is a model for the hand work, not a patch to install.
- **Decimal comma:** `{…_de}` values need the German form. `out_of_range` does it for its limits, the other places use the shared `german_number`.
- **Registry reads:** a limit read only for the sentence would add a citation to the row. All limits named here are already read by the condition.
- **Tests that read the text today:** `🧪️tests/📇️catalogue/🦀️.rs` (`no_design_case_hides_a_default`, `additional_checks_ask_for_their_other_inputs_and_zero_means_none`, and the E14.08 part of `every_offered_choice_of_every_design_case_reaches_its_own_branch_or_is_refused`) and `📇️catalogue/🧪️tests/🗣️german-reasons/🦀️.rs`, which the shared law replaces.

## Points for the coordinator

1. **E13.09** is drafted as decided: not applicable when 0 is entered, open when the input is missing. That the German annex has no exceptional snow load outside the lowland was not read in the annex. It is marked as unverified in the sentence, by the cited registry row and in the print list of the report.
2. **E11.03** must not use `not_offered`: the picker lists the categories of both annexes, so the list would contain the refused category.
3. **Not finite:** `Refusal::not_finite(key)` is used where an entered number is itself infinite or NaN (`Case::pos`, `Case::non_negative`, the tank inputs). The nine texts with the code `input.result-not-finite` stay: there every input is a finite number and only the calculated result overflows, so "must be a finite number" would be wrong advice.
4. **Law:** runs for both annexes in live since the evening of 23 December.
