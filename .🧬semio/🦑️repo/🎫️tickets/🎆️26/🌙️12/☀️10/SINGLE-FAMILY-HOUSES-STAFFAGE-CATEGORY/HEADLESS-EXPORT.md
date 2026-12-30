# Seasonal house exports

The single-asset export accepts `--season-place site --season-day <1–365>` for catalog houses. The house’s design coordinates and elevation drive the climate reference. At 1:500, the authored site plan includes north and view directions, seasonal planting, garden construction, and photovoltaic installations. The site appearance and outdoor activity follow local daily wind and lying-snow normals, which the season flags can override. Rain scenarios use the selected rain multiplier. Ordinal-day requests use noon as the activity reference. For a house-local date and hour, use `--season-place site --season-date 2028-06-21 --season-hour 0`. The time zone is that of the design site, and filenames include the civil date and hour. A supplied catalog station or coordinates select the thermal reference location without relocating the design or changing the site garden's outdoor weather.

The 3D batch export accepts `--house-month <1–12>`. It uses local seasonal geometry with a clear-weather noon reference, including site planting and photovoltaics in neutral models and the per-house ZIP. The authored asset digest stays comparable across seasons, while export keys also depend on the month for assets with designed contexts. An incremental ZIP excludes members from a different house export configuration and retains files on disk for scales or clips not selected by the current run. When no month is supplied the batch exports the technical catalog assets.

The selected reference dates and weather are included in single-asset drawing filenames. The two language-neutral scenarios in the model-batch suite validate the chapter through its normal CLI and batch entry points.

## Verification

The batch scenario writes a real Courtyard Pool House asset in winter and summer. It independently opens the ZIP with fflate and checks the neutral model member, preserved source digest, changed month key, same-month resume, and exclusion of winter members from a partial summer archive. The CLI scenario exports snow and clear-weather site plans, verifies the filename and checks the SVG with fast-xml-parser.

A complete CLI pass then exported and independently parsed all sixteen SVG site plans, for a snowy winter date and clear summer date at each of the eight houses. Every sheet contained its principal view annotation and the winter and summer vectors differed. The check exposed a sub-minimum projected gap between two hillside solar sails. The authored sculpture spacing was corrected before the successful all-house run.
