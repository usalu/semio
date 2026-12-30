# Temperature kinds (patch `temperature-kinds.patch`, not installed)

## Rule
- `Temperature`: absolute, held in K, shown in °C. `TemperatureDifference` (new, wire tag 24, scene tag 21): held and shown in K.
- Shared in compliance: `temperature_c`, `temperature_difference_k`, `celsius_ratio`, `rated_in_celsius`, `CheckBuilder::temperature_c_utilization` / `temperature_c_minimum` (ratio and verdict from °C numbers, quantities in K), `Remedy::field_number`.
- Apply: a temperature remedy writes °C into a field held in °C and K into a field held in K. The field's unit is told by `current` (the field in kelvin). Test `a_temperature_remedy_writes_the_unit_of_its_field`.

## Inventory
| Place | Before | Now |
|---|---|---|
| EN 1999 check rows, remedies (`q_temp`), fire fields, legend | °C under Temperature (wrong) | K |
| DIN 16798 zone rows and remedies | °C (wrong) | K, verdicts unchanged |
| VDI 3805 flow and return rows and remedies | °C (wrong) | K |
| EN 1994, EN 1992 scene fire fields, EN 1994 legends | °C (wrong) | K |
| EN 1991 fire time track | °C (wrong) | K |
| EN 1993 remedy (`celsius_field`, dimensionless) | number without unit | temperature in K |
| EN 1991 ΔT rows, ΔT and range remedies, thermal loads, ΔT field and diagram axis | difference under Temperature | TemperatureDifference |
| DIN 16798 night setback, EN 1993/1999 thermal loads, VDI 3805 excess temperature axis | difference | TemperatureDifference |
| EN 1991 gas temperature rows, DIN 4108 junction, EN 1993/1994 rows | absolute in K | unchanged |
| Diagram axes and tables that name "°C" and hold °C | display values | unchanged |

Norms without a producer change: EN 1990, 1995, 1996, 1997, 1998, ISO 16757, DIN 18599 (DIN 4108: display only).

## Small repeat of its own
EN 1999, VDI 3805, EN 1991, EN 1992, EN 1993 (DIN 16798 and EN 1994 are already among the planned repeats).

## Goldens and stored outcomes
- Golden run: scene goldens `🧫️fixtures/🏛️scene/🔣️.json` of EN 1999, EN 1991, EN 1994 (field values +273.15, legend bounds, load kinds); EN 1992 if it stores fire fields.
- Hand-corrected in the patch: compliance wire tags, `quantity-display.json`, viewport lowering test (range in °C), EN 1991 fire track test (K).
- Stored check outcomes: a search of the fixtures found no stored row of kind Temperature.

## Verified
- `git apply --check` against live: passes. No overlap with `lane-overlays-resting` files.
- `rustB-names` and `rustB-shapes` on a patched copy: no new finding. `rustB-visibility`: none on the revision before the DIN 16798 and EN 1999 ratio change.
- `quantity-display.test.ts`: passes. `quantity-enum-wire.test.ts` cannot load `protobufjs` in the scratch copy: not run.
- Not compiled, no Rust test run.

## Open
- EN 1991 `assumedGasTemperature` is stored, entered and shown in K (field meta and gauge). Showing it in °C needs the editor field and gauge to convert; not in this patch.
- Check with `git apply --check` again shortly before the installation (sessions still edit EN 1993, 1994, 1997).
