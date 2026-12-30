# Typed analysis localization

`run_analysis_localized` produces English and German generated titles, summaries, findings, metric labels and diagnostics for all twenty analysis kinds. The existing `run_analysis` delegates to English. Authored names, IDs, numeric metrics, units, diagnostic codes and existing ordering behavior are preserved. Conflict diagnostics use the typed localized adjacency inference; generated enum labels are translated separately from authored values.

The shared `localized.json` title fixture is checked independently by Ajv and i18next; the light Bun oracle passed (1 test, 41 assertions; receipt `20261226T230729356Z-38654-cd8jln`). The Rust regression consumes the same fixture and checks English wrapper title and summary, titles, IDs, metric values and units, finding counts and diagnostic identities. Since several existing analyses collect results through hash maps or sets, the regression compares those IDs as sets across separate evaluations.

Rustfmt parsed the modified inference source successfully (receipt `20261226T230749549Z-39874-iujsol`). Native compilation and execution remain pending; the independent fixture test does not execute the Rust implementation and does not verify generated summaries or findings.
