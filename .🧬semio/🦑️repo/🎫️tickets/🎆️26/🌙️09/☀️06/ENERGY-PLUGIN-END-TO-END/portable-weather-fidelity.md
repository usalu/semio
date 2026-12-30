# Portable EPW fidelity oracle

The Stdio natural-open fixture at `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/🏅️standards/🔖️energyplus/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/📖️natural-open/🔣️.json` already uses Python's CSV reader and tests a 24-record natural file. Its numerous repeated zero and other values cannot identify swaps or loss in every position. The companion `portable-weather-fidelity.epw` and `portable-weather-fidelity.expected.json` use one short record with 35 distinct lexical strings and all eight distinct headers. This synthetic file is a codec fidelity fixture, not an annual weather simulation input.

The expected JSON is the language-neutral authority. Location's nine fields, the exact text of the six middle header lines, all four fields of each data period, and each record's 35 strings in order must survive. Period count is derived from the number of periods; count and records-per-hour are integers, so leading zeros in those two values may normalize. Line endings may normalize to CRLF, and blank record lines may be discarded. Other record values are lexical strings: numerical equivalence does not excuse a changed spelling. This deliberately does not support quoted or multiline CSV fields, which the current natural codec does not parse as CSV quoting. It does not assert preservation of source bytes or claim that model portability exists.

Run the independent Python standard-library CSV reader through the repository wrapper:

`repo tools exec --light python -- <ticket>/portable-weather-fidelity-oracle.py`

This checks the fixed source against the fixed expected JSON, then tests all 35 field changes, all eight header changes, count and line-ending normalization, and truncated-row refusal. To check a source and an eventual exported/re-imported canonical EPW, pass both paths as arguments:

`repo tools exec --light python -- <ticket>/portable-weather-fidelity-oracle.py <source.epw> <reimported.epw>`

Both must match the independent expected fixture; comparing only the two files would miss a common loss. Production integration must actually emit the second EPW before using this as evidence. Undo/redo, cancellation, stale/concurrent replacement, complete annual simulation, and independent-profile transfer need separate native and browser tests. No native codec, export, or browser test was run as part of this fixture work.

The self-test passed through `repo tools exec --light python`, run 20261227T132059312Z-7002-2wak2t. This validates the oracle against its fixture and mutations; it does not validate the product implementation.

The explicit source-path invocation also passed (run 20261227T132110718Z-7504-eyl6bq).

The separate `portable-weather-fidelity-d3.mjs` uses the existing `d3-dsv` dependency declared by `✏️s/package.json` as a third-party CSV parser. From the repository root, run `repo tools exec --light bun -- <ticket>/portable-weather-fidelity-d3.mjs`. It matched the same expected location, six exact textual headers, periods and all 35 lexical fields; mutation checks for every field and header and count/line-ending normalization passed in run 20261227T132330675Z-14356-jwerx7. Pass source and exported/re-imported EPW paths as arguments to check both against the fixed expected semantics when the product can produce the latter. No product round trip has been run.
