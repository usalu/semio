# Regional relief and hillside selection

The overview omits the eye-dependent horizon entirely so that it cannot obscure the house from the reverse side. The two flat views at Connemara and Ghent use a continuation of the authored water or meadow level with perspective distances of 200 m and 100 m respectively. The horizon above that plane remains at the measured angle. These design distances fall inside the first 250 m sample ring, avoiding any assumption about missing offshore samples. The nine landscape tests passed 7,906 assertions including the projected heights of these two continuations.

The landscape option uses an authored foreground and a distant relief diagram, both in the model’s true-site alignment. The foreground interprets local features such as Lavaux vineyard terraces, the Roundstone shoreline, and the Amager allotment edge. The distant skyline trace is derived from EU-DEM v1.1 at eight concept origins. It is an adaptation of measurements made with funding by the European Union and is sourced through Open Topo Data. [EU-DEM dataset and attribution](https://www.opentopodata.org/datasets/eudem/) · [Open Topo Data API](https://www.opentopodata.org/api/)

Each origin has sixteen azimuths, starting at its principal view bearing and stepping clockwise by 22.5 degrees. Each azimuth has six samples at 250, 750, 2,000, 5,000, 12,000 and 30,000 metres. The committed data contains 768 positions. Missing cells remain null. The skyline computes the largest measured rise over horizontal distance in each of five sectors within 45 degrees of the view. Sparse elevation data may skip a ridge. The climate uses the rounded surface altitude at each design origin. The house footing, drainage, grade, and precise positions of landscape elements remain concepts. EU-DEM is a regional surface model, including above-ground objects, and its stated vertical accuracy is about 7 m RMSE.

The renderer projects each adjacent pair of valid angles from the authored eye onto a plane four metres behind the study foreground. Muted facets descend to the back edge of the foreground, replacing the earlier floating line. The Lavaux and Douro views also show two intermediate layers projected at the measured 250 m gradient and at 2,000 m for Lavaux or 750 m for Douro. Any band with a missing endpoint is omitted. Distance compression preserves the sampled angles only at that eye. These facets illustrate the relief profile and should never be read as survey geometry. The ticket landscape test checks the angles from the rendered vertices against independently calculated slopes and checks the signed volume of each facet.

## Siting check

The three hillside origins were compared with local candidates along the same principal bearings. The slope column compares surface readings 60 m uphill and 60 m downhill. The downhill observation 650 m from the chosen point checks that the immediate view opens toward lower ground. The dimensions of the houses and their authored retaining details follow the design grades.

| House | Previous incline toward view | Selected incline toward view | Chosen altitude | Altitude at 650 m |
| --- | ---: | ---: | ---: | ---: |
| Hillside Badminton, Lavaux | 14% descent | 28% descent | 540 m | 421 m |
| Slope Cantilever, Douro | 44% ascent | 17% descent | 456 m | 335 m |
| Stacked Box, Wachau | 3% descent | 16% descent | 216 m | 210 m |

The selected Lavaux reference sits on a steeper part of the same lake-facing slope. The revised Douro point lies on a south-facing fall and has a lower outlook in the principal sector. The Wachau point sits on a grade close to the design’s 15% intent. These adjustments concern concept siting within the selected regions. The coordinates carry no planning or development entitlement.

## Evidence

`compare-hillside-sites.cjs` enumerates the original and refined candidate grids. `measure-relief.cjs` retrieves and validates the designed coordinates against the public service. The site-relief feature checks the matrix schema, all coordinates, the altitude reference, the true sector bearings, the ring order and missing sample counts in TypeScript and Python. The model tests separately check the scene geometry using the relief fixture.

The site-catalog, site-bearing and site-relief TypeScript subjects passed against the final coordinates, including AJV validation. The landscape geometry rehearsal passed all eight houses against the revised elevation samples. The browser case now observes the loaded parcel and landscape model keys while the toggle is operated. Execution of that browser case is pending a current preview or build.
