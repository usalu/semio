# IFC2x3 quantity SI units: R231 shadow candidate

On the official IFC2x3 slab, the earlier inspector can show each quantity's independently assigned project SI unit: mm, m², and m³. A valid explicit SI unit takes precedence. A missing, ambiguous, malformed, incompatible or unsupported unit retains the existing unresolved project or explicit-reference presentation. IFC4 values and source bytes are unchanged. English and German unit labels distinguish project and explicit units.

The query adds one bounded IFC2x3 index only when quantity rows exist. It uses the existing total work counter, checkpoints, revision/source fence and cooperative continuation; it indexes once per query, resolves assignment candidates once per dimension, and does not mutate the graph or convert decimal values. Non-SI assignment members, prefixed area/volume and unsupported SI cases conservatively remain unresolved. The [unit audit](ifc-earlier-unit-resolution-audit.md) records independent schema and fixture evidence, including why prefixed area/volume is refused.

`ifc-earlier-unit-overlay.ts` exports `querySource`, `panelSource`, `updates`, `preimages`, `files` and `register`; SHA-256 `2e96ac38e692d6b186ce31844bc0d90c702b51dfd82b1f88a9f30522f03315d5`.

| Source | R231 preimage | Candidate postimage |
| --- | --- | --- |
| earlier_property_query.ts | `2b881451664d78383c2b13d251f2c752dc1e7c865d18063b1b0305c83e126e92` | `844cdb3ec84a3125de387aca024a386804e57ff6dab34723d4ed943916c67aa8` |
| earlier-property-panel.ts | `a888295a17bc8936ce72670ffd7d5fa5329b6ff32f4964cda623fcea1fde2b8d` | `b4c756342e34b75772d5319dafb06e07837006d2ebf0d07c1de7ff11a68559d4` |

Actual IFC2x3 owner baseline was red `20261229T190833779Z-40302-wxuovr`; candidate actual-owner, explicit, ambiguous, missing, mismatched, work-limit and late-staleness tests pass 3/9 `20261229T191232603Z-46727-dtrd9n`. Language-neutral SI schema vectors and independent WebIFC 0.0.81 original project/unit chain are in the audit. Strict TypeScript on composed candidate passed `20261229T191001857Z-42386-mfotz7`.

Ticket-built `🗑️generated/ifc-earlier-unit-a` passed actual Chromium 1/36 `20261229T191144141Z-45004-4ewliu`: original three units, valid explicit override, duplicate-default unresolved, English/German disclosure, read-only values and exact native downloads in all three cases. Its `app.js` SHA-256 is `6d8689f9f8349d31c624504506c6d0e537283c75257429be0fbee653c6960020`; `edition-worker.js` SHA-256 is `f1e74690eb84dcce179c7748a423a947a6880bc176e0fbbeb85c8fdf742fee6e`. Existing IFC4 binary64 browser regression also passed on this candidate `20261229T191215021Z-46023-1x4a28` (1/8).

The older `ifc-earlier-quantity-decimal.test.ts` and `ifc-earlier-quantity-browser.test.ts` intentionally assert the former unresolved official results and must be updated after the current frozen suite completes; they have not been edited in this lane. Full release suite, installed build and final inventory are release-owner work. No ordinary files were changed.
