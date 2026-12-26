# Second-run comparison trace

The results window reads the simulation's current `original_tool_run` payload through `ledger_of`. Its comparison table derives the current figures from that ledger. The Keep command independently reads the same published ledger and stores a snapshot of its comparable figures in the addressed window's configuration. It does not derive figures from the selected example name or cache a second model's figures. Thus duplicate 600 figures are consistent with retaining the old publication when the second run did not start or complete; the comparison code alone does not establish which event occurred.

The simulation window exposes `energy-run-start` when idle and `energy-results-rerun` after a terminal run. The acceptance sequence must front that window, verify a new run actually transitions away from the previous completion, and wait for its own completion before keeping or comparing figures. It must also verify the loaded model identity, such as `Name: BESTEST 900`, before starting: a fixture navigation label and a global ready surface do not by themselves prove the model swap was published. Assert distinct expected annual figures for 600 and 900, not merely two columns.

No independent application defect was demonstrated in this source trace. A real rebuilt two-model acceptance run remains necessary to determine whether there is also a model-publication or run-start defect. The staged result and independent 900 evidence do not prove the combined workflow.

## Settings and export replay

On the staged Pages folder, `81-two-runs` with prices, GModG factors, both ideal-load factors, and all three exports passed 28/28 with mouse activation of the second Keep. A second run with keyboard Enter for that Keep also passed 28/28. Each retained 10288.7 and 4208.6 kWh, with no console errors. The narrower original no-settings run passed 16/16. The replay waits three seconds after each action; it does not reproduce every earlier interaction in `80-results`. Settings and exports alone therefore do not explain the failing broader sequence, and the difference in timing or prior interactions remains unproven. The optional `ENERGY_COMPARISON_SETTINGS` and `ENERGY_COMPARISON_KEYBOARD` flags retain these probes.

## Run identity and rapid actions

The previous annual helper checked `Finalized` against `energy-result`, whose text describes the result but never contains that state label, then accepted a global matching label. It could therefore report the second run complete in 167 ms while the old result remained visible. The helper now records `energy-run` identity, waits for a new identity, and waits for that same run's simulation live region to show Finalized. The second run then took 12.7 s in the staged replay.

Before that correction, removing the post-results and post-section delays produced the same visible symptom as case 80: current 4208.6, #1 10288.7, no #2, and no console error. The initial Keep target count was zero; the later click resolved but did not produce the update. After identity-scoped completion the same rapid view sequence passed 17/17 with a unique, enabled, hit-tested Keep control. This evidence supports a run/view publication race but does not establish a product-side cause for every failed click.

The full case 80 was then run alone against the staged Pages folder with the corrected identity wait: 74/74 checks passed and no console errors. This included all earlier section, price, factor and export interactions, both kept model figures, and the post-run rename and outdated banner.
