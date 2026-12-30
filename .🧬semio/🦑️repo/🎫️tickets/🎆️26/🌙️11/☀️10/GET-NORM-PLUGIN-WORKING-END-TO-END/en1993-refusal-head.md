# EN 1993: refusal texts, record of the conversion (23 Dec)

Installed in live on 23 December, about 18:08. The list below is the draft the conversion started from; where code and list differ, the code counts (`📇️catalogue/🧪️tests/refusals.json` holds the tested texts).

Wording for the conversion, which starts right after EN 1993's first small run; until then the norm folder stays unchanged. Places are below `🧬️schema/💡️inferences/⚖️checks/📇️catalogue/🧮️evaluators`, lines as in live on 23 Dec, 17:15. Built by `en1993-refusal-texts.py` from the code and the input vocabulary; do not edit by hand (the introduction is `en1993-refusal-head.md`).

The @total places divide into @script that `rustB-refusal-apply.py` writes from `en1993-refusal-texts.json` and @hand by hand. The first version of the JSON let the script place 123, but 20 of its entries joined two codes and two sentences and several named inputs of two callers; those are now under "By hand" and no longer in the JSON.

## Before the rows

Helpers in `🧮️evaluators/🦀️.rs`:

```rust
impl Inputs<'_> {
    pub fn positive(&self, key: &str) -> Result<f64, Refusal>      // n(key), then out_of_range(key, (Bound::Excluded(0.0), Bound::Unbounded))
    pub fn non_negative(&self, key: &str) -> Result<f64, Refusal>  // n(key), then out_of_range(key, 0.0..)
}
```

- `positive` and `non_negative` replace the copies in the detail modules (`positive`, `range`, `stress`, `nonnegative`, `dimension`) and all "Enter finite …" texts. They must also refuse infinite values, as today.
- `both(…)` in the column "how" stands for the public number helper of the shared type (English 12.5, German 12,5), which agent a5aa adds; EN 1993 writes none of its own. Take its real name and form from the shared crate.
- Fields in braces, such as `{key}`, are variables in scope. `lattice_factor` and `toe_category` get the keys from their caller.
- The registry reads inside a refusal must not add a citation that the row did not have: take the limit from the variable that decided where there is one.

Call sites in `📇️catalogue/🦀️.rs`: five, not two. C93-34, C93-35 and C93-36 discard the refusal (`Err(_)`) and show a fixed sentence without an input; the shared law would fail on them. All five become `refusal.row::<En1993Cases>(…)`.
