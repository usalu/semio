# DIN V 18599-4 room-index evidence slice

## Exact evidence and scope

The [dena 2023 guide, §10.2.1, printed pages 172–173](https://www.dena.de/fileadmin/dena/Publikationen/PDFs/2023/LEITFADEN_ENERGETISCHE_GEBAEUDEBILANZIERUNG_NACH_DIN_V_18599.pdf#page=173), explicitly discusses the 2018 table method and gives the dimensionless room index k = a × b / (h × (a + b)), with h the positive height difference between the luminaire plane and work plane. The value is independent of façade daylight: it characterizes the artificial-light calculation area. The guide permits using the k = 0.6 tabular reference when k < 0.6. This is a table-selection simplification; it does not change the actual geometric index and does not establish how to interpolate, round or extrapolate other table entries.

An independently published [AMEV lighting example](https://www.umwelt-online.de/regelwerk/cgi-bin/suchausgabe.cgi?pfad=%2Ft_regeln%2Famev%2F0167_25.htm&such=Pr%EF%BF%BDfungen+Berlin) gives dimensions 3.6 m × 4.8 m and height difference 1.95 m, leading to approximately 1.05. An exact neutral fixture should expect 17.28 / 16.38 = 1.054945054945…, and also cover symmetry under swapping sides; 2 m × 2 m with h = 2 m yields 0.5, while 2 m × 3 m with h = 2 m yields 0.6. Reject zero, negative, nonfinite or overflowed geometry and absent evidence. A SQLite arithmetic expression or a separately written decimal implementation can act as independent oracle.

## Current ownership and route

DE-04 currently covers the recorded zone lighting power, not a geometry-derived room index. Snapshot Zone stores lighting_power_w_m2, while LightingSystem stores a control factor; no luminaire-plane elevation is present. Existing FacadeDaylightEvidence happens to store room width/depth and workplane height for a different scope but does not establish that its room equals the lighting calculation area or specify the luminaire plane. Do not silently reuse the façade lintel or ceiling as luminaire height, and do not infer a lighting calculation area from a whole building zone.

A complete narrow vertical slice would add optional, explicitly referenced rectangular lighting-area evidence to the schema's Rust, TypeScript, GraphQL, JSON and proto declarations (two plan dimensions and luminaire/workplane heights), plus the existing mutation/editor and English/German properties route; a pure calculator returns the actual dimensionless k and an optional low-index table-selection note. Report it as a bounded calculation without overwriting lighting_power_w_m2 or asserting complete lighting energy compliance. Wire the test fixture to the calculator, report and durable save/round-trip; retain DE-04 and add a distinct trace row. Any later adoption of the full table method requires separately verified lighting type, tabular selection/interpolation and factors, rather than inventing defaults.

No product files changed.
