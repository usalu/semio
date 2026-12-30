# Standalone IFC Pages R182

Staged and independently verified on December 29 at 13:49 UTC. The 8 static files total 6,470,203 bytes. Inventory SHA-256 `8dbf050dcf132bad03375abe25b25101be5fb645c2188f0c4f1750c173582325`. R183 has since replaced this checkpoint in the local Pages checkout.

Changing English or German relabels the active inspector while preserving unsubmitted geometry, the current field and property, and the entity-search page for stable queries. The earlier-edition property panel relabels the existing options and keeps the selected row identity. 

- R181 Chromium reproduced extrusion depth 4.25 reverting to 3, placement X 2.75 reverting to 0, rotation 37 clearing and a selected second IFC4.3 property resetting to the first. The pinned real suite recorded two failures in `20261229T134150481Z-47323-vazlzw`.
- R182 Chromium kept all three geometry values. With the number field containing raw incomplete exponent input `4e`, switching languages kept the browser's bad-input state. Typing `1` then produced `4e1`. The unsubmitted changes left the 945-byte IFC export unchanged in `20261229T134913628Z-81935-fxs0qz`.
- The managed Chromium regression passed 3 checks and 15 assertions in `20261229T134841024Z-77844-yy0doj`. It covered the geometry inputs, current custom property and authorized earlier-edition draft. The [locale implementation report](ifc-locale-draft-report.md) records independent JSDOM coverage, including search pagination and option identity.
- Strict TypeScript `20261229T134832407Z-77550-yrrt1v`, two-build authentication `20261229T134841056Z-77842-7jkaq0`, guarded install `20261229T134913629Z-81934-m08x8a`, ordinary build `20261229T134920035Z-82631-abd9fc`, ordinary byte comparison `20261229T134928757Z-83792-6weso2`, stage `20261229T134936644Z-84933-yznwr2`, independent checkout `20261229T135016546Z-88971-caz95y`.
