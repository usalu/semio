# R155 explains when distance measurement is unavailable

An earlier-edition model can have a usable preview while remaining outside the verified geometry and unit conditions for distance measurement. When this occurs, the disabled Measure distance control points to a visible live status in the selected language. The status clears when a subsequent measurable model is opened.

The authenticated R155 candidate showed the English status for an IFC4 fixture with mixed frames. Chromium verified that the disabled control had `aria-describedby=measure-notice` and that the notice was a status. Switching to German translated the notice. Opening the IFC2X3 fixture with a single verified geometry frame enabled Abstand messen and cleared the description and notice.

The packaged Worker and JSDOM case reproduced the missing description against R154 (`20261228T190741662Z-36908-xo6nsw`) and passed against R155 (`20261228T190907605Z-63506-movtnn`). Two independent candidate bundles authenticated under `20261228T190902267Z-61794-megh6f`. Strict ordinary TypeScript passed (`20261228T191336913Z-45066-f9ngvh`). The ordinary bundle matched the authenticated candidate (`20261228T191342966Z-46841-b3d9wm`).

The checkout holds eight payloads totaling 6,385,189 bytes with manifest `e0e96b13cf727094037842bc7ec184ec0d4e926ec50e1c7194e9a3f61f3d2ca3`. Staging and independent verification receipts are `20261228T191346511Z-47689-cfcjle` and `20261228T191354080Z-49926-9smzal`. The user retains commit and push.

The full standalone regression suite against the R155 packaged Worker passed 107 tests and 481 assertions across 14 files (`20261228T191554512Z-86025-sv4poh`).
