# IFC4.3 logical property candidate

Ticket-only `ifc-logical-overlay.ts` exports `logicalPropertiesSource`, `logicalAppSource`, `logicalHtmlSource`, `pins`, and `register`. Existing private scalar property inspection now accepts the three `IFCLOGICAL` values and uses the existing Boolean select with an `Unknown` / `Unbekannt` option, enabled and visible only for `IFCLOGICAL`. Existing `IFCBOOLEAN` remains strictly two-state. The existing ownership, type-inheritance, draft, history, locale and domain-validation paths remain in control. This scope does not add logical property creation or change earlier-edition editing.

| Source under IFC4.3 `🧪️prototype` | SHA-256 preimage | SHA-256 postimage |
| --- | --- | --- |
| `app.ts` | `809c4dc953dc5064818af3cb1cb1332df568fd733f9d253b672ce7a8d5c59cb0` | `640bac744c5c6f818689fd5ae7cfd49ade3fcaeeadc6fb3b2409383db0831a51` |
| `properties.ts` | `6de2c9611b840607fa23607fbebd6c1f2be08d56cef0bc8d2cec89bfc3651f57` | `5d2787c78bc5647b22f14dd0a990f07370d572d8d9dbf8bb0e56871972e25088` |
| `index.html` | `cc9deb5eec412f4f64265985d0aacd2281113e128def2591e3ec492a50ba5414` | `cc04ee66bcd758a8ede58a32831f0c2d8c7a5ced139f377af9a0c6dfe6cb40a2` |

Baseline red `20261229T145200869Z-21757-w0z567`; actual IFC4.3 catalog independently confirmed accepts `IFCLOGICAL(.U.)` and rejects `IFCBOOLEAN(.U.)`. Neutral suite passes 6 tests / 24 assertions for all values, shared and inherited ownership, actual history mutations, undo/redo and STEP export/reimport `20261229T145344015Z-25690-uq24ly`. The real app in JSDOM passes EN/DE option labels, preserving a pending selection across locale change, Keep/Discard, Boolean option restriction and an initial accepted edit `20261229T145500580Z-29933-o8dqft`. WebIFC 0.0.81 independently reads history-exported T/F/U as IFCLOGICAL true/false/undefined, respectively; WebIFC exposes unknown as undefined `20261229T145535829Z-30695-i5ngym`. Strict TypeScript on both transformed sources passes `20261229T145535652Z-30696-jjpz6b`.

No ordinary source edits or browser/build were made. Browser integration should exercise logical U → T → U, property navigation Keep/Discard, language change while pending, Boolean two-state, and exported IFC.
