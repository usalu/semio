# House conditions and solar verification

The viewer presents the house site, calendar, cloud cover and a localized site and planting disclosure. The date, hour and cloud share the persisted conditions and address, and drive the context scene; see calendar-address.md for the subsequent calendar changes. The model light is world-space and uses the fixed design-site timezone, coordinates and model north.

The solar calculation uses the NOAA equations without atmospheric refraction. At the NREL SPA example (2003-10-17T19:30:30Z, 39.742476° N, 105.1786° W), elevation is 39.8721° and azimuth 194.3426°, against the SPA reference approximately 39.88° and 194.34°. Independent SunCalc gives 39.9459° and 193.9907°. At Zurich on 2026-06-21T12:00Z, this implementation gives 65.1901° and 197.8164°, and SunCalc gives 65.2001° and 197.7269°. Both differ by under 0.5°. Civil-time checks return no instant in the 2026 Zurich spring gap and choose 00:00Z in the autumn overlap.

The test-file and typecheck repository jobs were submitted but timed out after 300 seconds under host capacity pressure. The numerical and timezone cases above were independently executed with the repo-managed Node runtime and installed SunCalc. Browser verification and full repository test outcomes are tracked by the release worker.

House weather normals and season-derived thermal context use the fixed house coordinates and concept design elevation from the site profile. The shared place control still describes the general archive conditions. Visual verification of cast shadows is blocked by host capacity. Syntax transpilation completed without diagnostics.

Across all eight design locations, a 96-instant sweep used local 06:00, 12:00 and 18:00 on the March and September equinox dates and June and December solstice dates. All instants round-tripped through the site time zone. The largest SunCalc differences were 0.219° in elevation and 0.240° in azimuth, below the 0.5° tolerance. The sample is implemented in the solar suite and ran independently through the repo-managed Bun runtime.
