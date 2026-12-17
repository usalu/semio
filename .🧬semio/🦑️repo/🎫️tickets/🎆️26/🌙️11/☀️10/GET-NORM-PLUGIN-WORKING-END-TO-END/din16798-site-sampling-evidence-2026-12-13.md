# DIN EN 16798 Part 17 Site Sampling Evidence

DIN published its current German text in September 2019. It still adopts EN 16798-17:2017. The EN contents distinguish sampling for the site check in §5.5 from the completed inspection report in §8. An EU-funded technical deliverable reproduces the relevant report entry for both Method 1 and Method 2, identifying the building parts or components inspected and the number of measurements performed. [DIN edition](https://www.dinmedia.de/en/standard/din-en-16798-17/307217372) · [EN contents](https://webstore.ansi.org/preview-pages/DS/preview_M289168CURES.pdf#page=4) · [SmartLivingEPC, Table 17](https://www.smartlivingepc.eu/en/Project%20Results%20%20Documents/Deliverables/D2.1.pdf#page=95)

The sampling evidence records the inspected scope, number of measurements performed and an inspection record reference. An explicit zero preserves the distinction between a visual sample and a measurement count left unanswered. A partial record requires further evidence. A complete record confirms those reporting fields only. Assessment of the sampling plan's adequacy and legal inspection obligations requires further evidence. Fixtures below are synthetic and use no published project data.

## Verification as of 05:28 UTC

- Independent SQLite oracle compared all 11 neutral cases in `20261213T052356953Z-28232-kg1kbp`.
- Isolated native Rust test compared the same 11 cases in `20261213T052709625Z-31566-gfusvf`; the same run parsed the four changed Rust sources. The registered full report test covers no input, partial input and a documented zero. It still needs native execution.
- The guarded trace-twin refresh verified 34 DIN EN 16798 requirements in `20261213T052755373Z-32965-e0112e`. VE-12 remains open for other technical procedures.
- Full trace check passed for all 15 families in `20261213T052804814Z-33140-5yafnq`. This is source-trace evidence.

## Mounted acceptance authored at 05:36 UTC

The selected ventilation system exposes all three sampling inputs in a dedicated bilingual group, including when a partial or older inspection object omits those keys. The integer field keeps an unanswered count blank. Its clear action writes only the nullable count and preserves the scope and reference. The generic renderer uses the existing numeric input and its normal exact edit pathway. A native renderer law covers absent fields, explicit zero, and the localized clear action.

The full wire and SQLite run `20261213T053326554Z-37466-tudr5z` passed 38 cases with 227 assertions. The updated registered browser suite `20261213T053448533Z-38462-jpbff5` passed 23 non-hosted cases with 258 assertions. Both hosted inspection cases are registered for the exact release route and exercise independent edit receipts, documented zero in the selected report, then the incomplete result after clearing only the count. The signed cohort is absent and those hosted cases remain unrun. [Wire and native-owner evidence](din16798-site-sampling-owner-wire-2026-12-13.md)
