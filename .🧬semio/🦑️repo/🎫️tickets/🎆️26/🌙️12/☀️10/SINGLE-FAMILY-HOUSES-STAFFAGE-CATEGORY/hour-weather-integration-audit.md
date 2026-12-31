# House hour and weather integration audit

Read-only source audit; no runtime or visual test was performed. Paths below are relative to `🎓️teaching/🏛️architecture/🧍️staffage`.

## Propagation

- React `🎯️targets/⚛️react/🔨️modules/🌍️conditions/🪝️season/🟦️.ts:43-65` resolves a site calendar, exterior weather and local climate, calls `houseSceneAppearance`, then applies `withHouseContext`. The detail page passes the seasoned asset into its viewer and export panel (`🎯️targets/⚛️react/🔨️modules/🔬️detail/🟦️.tsx:152-156`).
- The model viewer calculates solar lighting from the site calendar and weather cloud in `🎯️targets/⚛️react/🔨️modules/🌍️conditions/☀️solar/🎛️controls.tsx:59-71`, and passes it to the 3D figure (`🎯️targets/⚛️react/🔨️modules/🎛️viewer/🟦️.tsx:336`).
- The custom element parses season attributes and asynchronously derives a house via `🎯️targets/⚛️react/🔨️modules/🌍️conditions/🍂️engine/🚪️gate/🟦️.ts:55-64`, using shared `houseScene`. Its model separately computes solar lighting (`🎯️targets/⚛️react/🔨️modules/🧩️element/🟦️.ts:390-401`).
- The CLI parses date, hour and weather (`🔨️modules/📤️export/🎬️cli/🍂️season/🟦️.ts:53-74`), then separately reconstructs a house scene (lines 110-117).

## Concrete differences

1. **CLI does not use the same scene appearance as viewer and embed.** Shared `🔨️modules/🗂️catalog/🏠️house/🌳️context/🏞️scene/🟦️.ts:19-24` passes zero snow depth unless the resolved finish is snow, but CLI passes `outside.snowM` unconditionally (CLI line 117). Thus when the finish is not snow while residual snow depth is nonzero, export may generate different geometry. CLI also assumes daylight for any ordinal-only request (line 115), whereas shared appearance always computes solar elevation, including at the noon calendar constructed by `houseCalendar` (scene lines 12-15, 22); this differs at locations and dates without daylight. Use the same scene resolver to remove duplicated decisions.
2. **Site defaults are local date but noon, not the current local hour.** The element resolves the local civil date but does not insert the local hour (`🎯️targets/⚛️react/🔨️modules/🌍️conditions/🍂️engine/🚪️gate/📍️site.ts:13-15`); `readConditions` defaults missing hour to 12 (`🎯️targets/⚛️react/🔨️modules/🌍️conditions/🟦️.ts:145-148`). React similarly defaults to hour 12 even when it knows the local time (`🎯️targets/⚛️react/🔨️modules/🌍️conditions/☀️solar/🎛️controls.tsx:24-29`). Explicitly selected date and hour are propagated; this finding concerns initial defaults only.
3. **Without season attributes the embedded house remains authored.** Element `#seasoned` returns the authored asset when conditions are null (`🎯️targets/⚛️react/🔨️modules/🧩️element/🟦️.ts:242-245`), and `#renderModel` supplies solar lighting only when conditions exist (lines 393-401). Whether automatic local conditions should apply without an explicit `season-at=site` is a product contract decision.

These observations are from code inspection and do not establish all houses' visual quality or test every weather state.
