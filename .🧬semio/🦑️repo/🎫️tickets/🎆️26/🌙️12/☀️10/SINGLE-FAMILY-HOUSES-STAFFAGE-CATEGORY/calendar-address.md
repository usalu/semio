# House calendar and conditions address

The optional civil calendar belongs to the existing shared conditions event and climate schema. Its `date=YYYY-MM-DD` and `hour=H` parameters round trip with the existing `day`, site and weather parameters. The calendar controls push history entries; the existing conditions address bridge reads them for back and forward. Viewer navigation preserves the conditions parameters. Changing the shared ordinal remaps the civil month and day while retaining the year and hour; 29 February maps to ordinal 59.

The lightweight `calendar-check.cjs` check passed the leap-day address round trip, invalid calendar rejection, ordinal reconciliation and AJV validation against the climate schema. Tests also cover the SunCalc reference and Zurich daylight-saving gap and overlap. The house browser scenario was extended for leap date, hour, back/forward and reload. The repository test-file request for the solar tests timed out after 300 seconds; site test and typecheck requests remained queued at report time. A release build and visual/browser test require an available worker.

When cloud is not explicitly overridden, the house slider and world light use the site-specific daily climate normal once the lazy climate engine is ready.
