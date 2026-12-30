# R279 IFC grid polyline support

Straight native two-dimensional grid curves may contain interior vertices. The same bounded curve reader now accepts a monotonic collinear polyline for the axis preview and for the grid placement it defines. Bends, reversals, repeats, and an oblique point displaced by one representable step remain outside that path.

The retained official fixture's curve #111 received an intermediate Cartesian point #3000. The browser displayed ten axes, preserved mixed body pixels, measured the original 23 m first axis, and exported the derivative byte-for-byte. The baseline regression lost the axes on the derivative. The independent WebIFC and Three.js check found all 524 original records unchanged, a 23 m first curve, and SHA-256 `e9cfc75ffdf68799b54e15659e2308793acb27e39725ee96a6f358f84a3b04a7`.

| Evidence | Managed run |
| --- | --- |
| Baseline failing regression | `20261229T234948951Z-49098-jy8wl1` |
| Exact monotonicity and orientation tests, 2 tests and 20 assertions | `20261229T235816657Z-59240-lbmlim` |
| Chromium focused rerun, 3 tests and 38 assertions | `20261229T235816614Z-59241-cfna4d` |
| Independent WebIFC and Three.js | `20261229T235847069Z-59822-nwldd1` |
| Strict ordinary TypeScript | `20261229T235914798Z-60224-5ngrjt` |
| Ordinary build matches both virtual builds | `20261230T000144245Z-63133-8ugg96` |
| Pages stage and independent comparison | `20261230T000202161Z-63549-anyxa2`, `20261230T000213806Z-63909-2vm1oc` |

An earlier combined Chromium run timed out during the separate isolation case while waiting for an imported entity. The exact focused rerun and subsequent diagnostic imports passed. The [import audit](ifc-grid-import-timeout-audit.md) preserves the first outcome and the limits of the diagnosis.

The release inventory is `47bf3e4d576c154f193601d293702c2cf6933d03d748a0c4dd70b97e9e366526`, eight files and 6,651,915 bytes. The Pages checkout was verified locally for the user's commit and push.
