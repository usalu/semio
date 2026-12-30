
## Accessible space cell context

The editable table kit passes each authored cell label directly to the input's accessible label. The Spaces register previously supplied only the column name, making rows and quantity units indistinguishable to screen readers. Labels now include the localized field, one-based row position, quantity unit when supplied, and current space name; empty values are omitted and the existing UI text capacity bounds the result. Name label examples: Name · Space 1 · Lobby; Name · Raum 1 · Lobby. Row identity, selection, drafts, display formatting and command payloads are unchanged. Long names can be clipped after the row and unit context.

Neutral JSON schema and fixture cover English, German, units and an unnamed row. Ajv/Lodash independently reproduced the fixture (1 test, 4 assertions); rustfmt parsed the register source. Rust fixture/projection tests and integrated browser/screen-reader testing remain pending. The table kit's separate paged long-value editor does not consume the per-cell input label, so that path is not covered by this change.

### Long values in editable Space cells

The shared table kit now supplies the localized column and row label to its named text-draft scene, so the exact same label is available when a value needs the paged editor. The neutral fixture covers English and German long-cell cases, and the mounted Rust fixture projects an overflow cell in both languages. The combined independent checks passed 13 assertions under `20261226T223808449Z-22025-ecss6v`. The two Rust sources parsed under `20261226T223816102Z-22682-hsc6m0`; mounted native execution remains pending.
