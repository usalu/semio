# Exterior weather in seasonal house scenes

The browser model and seasonal single-house export now apply the selected site's wind and lying-snow values for the chosen day. Explicit wind and snow settings take priority, including zero. The outdoor scene samples open-air weather independently of greenhouse or room settings. Solar lighting samples cloud at the same exact site coordinates. The house viewer reads the civil calendar once per scene and resolves the local daylight and climate day together.

Wind can move visitors indoors and snow changes the ground material and the outdoor activity when daylight and the shelter thresholds permit it. The daily climate represents local normals and selected anomalies, so the calendar year controls civil time and sun position. The scene uses the committed reference climate and selected weather settings in each calendar year.

The two shared house-weather scenarios passed in the repo-managed Bun runtime against the Ajv reference cases. The CLI scenario used the real Hillside Badminton House, January 1 and a temperature anomaly of −3 K. The underlying daily climate produced 0.512 m of modeled lying snow. The default snow and room-shelter attempts both produced `site-d1-snow` for the exterior. The explicit zero-snow attempt produced `site-d1-damp` because the modeled rain remained 3.11 mm. Setting both snow and rain to zero produced `site-d1-clear`. The live browser test is tracked in the release report.

## Civil-hour exports and thermal conditions

Browser thermal conditions and headless house exports now use the same local solar calculation as the scene. The thermal model estimates hourly air temperature from the day's minimum and maximum with a cosine spanning a 03:00 minimum and 15:00 maximum. Irradiance follows the geometric solar elevation and reaches zero at night. The modeled curve represents a design-study day, with the original standard-noon reference for ordinal-only requests.

The Douro Slope Cantilever case passed against SunCalc at noon and midnight on 21 June 2028. The noontime model showed an outdoor visitor and nonzero solar load. The midnight model had no outdoor visitor or solar load, and the estimated air was cooler. Both actual 1:500 SVG exports passed independent XML validation and carried distinct hour-specific filenames. The five existing daily-climate subjects also passed through the repo-managed runtime.

Ground finish and outdoor activity now use the modeled daily precipitation amount when the site climate is available. The scene uses 2.5 mm for the damp finish and 8 mm for sheltering visitors, as visual-study thresholds. A rain multiplier applied to a dry day leaves surfaces dry. The rain, civil-hour, default snow, and March garden integration scenarios passed. The March case compared the plan canopy range with Three.js, checked the same oak color in the foreground landscape, and proved that the separate visual stages receive different scene keys.

Climate-day conversion uses the selected site's month and day directly. The address and schema rehearsal passed for leap day, ordinal synchronization and a date skipped in the browser's own time zone.

For a fixed house model, the controls show the authored region and the civil date and hour. Restoring normal weather clears the overrides and preserves the date, hour, and camera. The address rehearsal passed for the leap-day example.

## Shared browser scene and export metadata

The house detail view now prepares one seasonal asset for the model viewer, planting register, and export panel. The planting register reports the foliage and bloom levels drawn on the selected date, plus the reference flowering months. Browser export metadata uses the house-local date and hour. Its thermal reference follows the same site, calendar, and conditions as the viewer when the weather reference is selected.

The browser-label and CLI checks agreed on `site-2028-06-21-h12` for the Douro case. The live register was also rendered with React in English and German and independently parsed. Its modeled *Narcissus triandrus* row was at full foliage and bloom on the March sample and reported zero for both on the July sample. Run `garden-stage-check.ts` from the repository root through the repo-managed Bun runtime to reproduce the markup check.

The eye-level outlook uses the selected solar elevation and cloud cover for its automatic sky color. The palette interpolates between night, twilight, clear daylight and overcast daylight. The six color samples passed against Three.js. The browser background picker keeps its explicit color choices.

A house’s Daily rainfall control replaces the selected scene day’s precipitation in millimetres. Explicit zero persists in the address and clears only through a reset. The annual precipitation multiplier and garden phenology keep their own climate inputs. [Daily rainfall checks](RAIN-OVERRIDE.md)

The civil-hour scenario now covers 40 actual seasonal house exports across all eight sites, with five selected civil hours on the June and December solstices. SunCalc confirms the daylight at the current authored coordinates. The test checks UTC timestamps against the winter and summer offsets, outdoor visitor geometry and positive solar load when the sun is up. Synthetic dry and calm conditions keep weather thresholds from obscuring the daylight check.

All seven house-weather feature scenarios passed the native adapter comparisons after the full-site expansion (run `20261230T072751815Z-99529-4xmet3`). The 40-observation civil-time comparison includes the model visitor and solar load at dawn, noon, evening and midnight where specified. Each site's dry summer noon estimate was warmer than its summer midnight estimate.
