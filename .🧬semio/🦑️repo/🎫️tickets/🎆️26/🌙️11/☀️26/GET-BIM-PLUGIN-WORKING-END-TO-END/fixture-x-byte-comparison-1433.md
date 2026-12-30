# Fixed-hand stair: x byte comparison and gate risk

For each of the five files below, current NEXT, prepared `~/.sbct/live-merge`, and staged x contain zero bytes, SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`. Current live files are nonempty valid JSON:

| Relative to `🧪️tests/🧫️fixtures/🧬️mutations/🔀️mirror-elements/🚧️fixed-hand-stair` | Live bytes | Live SHA-256 |
| --- | ---: | --- |
| `🎯️outcome/🔣️.json` | 86 | `758a64cdbd75192448f83f96602915e3e52711f8d913ef2c91394f22edcfbbe2` |
| `📸️snapshot/➡️after/🔣️.json` | 3849 | `9ae7c6ff1628065c971205c40f49daf5ef3c94eb737642558224a2d20e6918d8` |
| `📸️snapshot/⬅️before/🔣️.json` | 3849 | `9ae7c6ff1628065c971205c40f49daf5ef3c94eb737642558224a2d20e6918d8` |
| `🔺️diff/🔣️.json` | 3 | `ca3d163bab055381827226140568f3bef7eaac187cebd76878e0b63e9e442356` |
| `🦠️mutation/🔣️.json` | 151 | `c58f77e269997e9e7a417237343993b02ca99ee641cb72ea0c75300e3e605713` |

These are not excluded by the current Rust fixture discovery. The separate [fixture audit](FIXED-HAND-STAIR-AUDIT-1432.md) identifies the test and production source anchors, the reflected U-turn rejection, and the lack of this case in the BDD examples. The outcome file exists in x, so its case is discovered; empty documents fail JSON parsing when the fixture laws execute. Whether a particular managed gate selects those Rust tests must be confirmed from that gate; the affected suite itself is demonstrably incompatible with the staged files.

Preserve coverage by retaining a reviewed, complete, internally consistent fixture quintet (the current live quintet is a concrete candidate and matches the current refusal contract), rechecking all five live hashes before selection and rerunning the affected fixture laws against the final selected source. Do not retain an empty outcome to mark an incomplete case, or remove the case and silently lose its rejection coverage. No source was changed and no tests were run in this audit.
