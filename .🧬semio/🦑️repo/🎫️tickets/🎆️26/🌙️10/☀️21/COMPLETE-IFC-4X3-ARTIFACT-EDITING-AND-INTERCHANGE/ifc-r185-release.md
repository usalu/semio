# Standalone IFC Pages R185

Staged and independently verified on December 29 at 14:02 UTC. The 8 static files total 6,470,467 bytes with inventory SHA-256 `4bddb1754f0d052fbd3d37c8adacc1c8b5107d56286e1cf59205350e9f0a5d78`. R186 has since replaced this checkpoint in the local Pages checkout.

The file-drop affordance now shares the same eligibility check as model replacement. A draft chooser, recovery form, replacement confirmation or diagnostic dialog blocks both the copy affordance and opening the dropped file. Closing the dialog makes the next drop available. Blocked file drags still suppress the browser's default navigation.

- Playwright sent a local IFC file drag through Chromium's native drag injection. R184 displayed the drop overlay over the modal and failed the assertion. R185 kept the dialog active, hid the overlay and opened the wall after the dialog closed. The paired real browser receipt is `20261229T140124483Z-27039-2q9g6g`.
- The ordinary focused set passed 15 checks and 59 assertions in `20261229T140158728Z-29502-14o6ij`. The [drop gate report](ifc-drop-gate-report.md) records the first red and green handler checks. The final candidate also narrows the active language through its eligibility check. Strict TypeScript `20261229T140158809Z-29503-1yio3b`.
- Two-build authentication `20261229T140124473Z-27036-x5styk`, guarded install `20261229T140158529Z-29485-p1baj7`, ordinary build `20261229T140158807Z-29504-9gkzky`, ordinary byte comparison `20261229T140205637Z-29989-ukl86u`, stage `20261229T140209131Z-30268-3ez9w5`, independent checkout `20261229T140248552Z-34273-erthmn`.
