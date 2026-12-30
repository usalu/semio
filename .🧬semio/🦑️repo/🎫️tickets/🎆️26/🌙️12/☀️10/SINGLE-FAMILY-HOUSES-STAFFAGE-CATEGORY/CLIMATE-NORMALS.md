# House climate normals

The eight house sites use NASA POWER point data, obtained on 2026-12-30. POWER's MERRA-2 meteorological source has a 0.5° latitude × 0.625° longitude grid and its CERES SYN1deg cloud source has a 1° × 1° grid. The estimates represent grid cells at those resolutions. Saint-Loup and Lavaux are especially sensitive to altitude within a grid cell. POWER returns the native meteorological grid-cell mean elevation, recorded as sourceElevationM; it can differ substantially from the site elevation, particularly Montpellier (472.31 m versus 94 m) and Lavaux (1055.82 m versus 540 m). The retained values are the raw grid estimates. The application adjusts minimum and maximum temperatures to the design elevation using its 6.5 K/km lapse rule. Precipitation, humidity, wind and cloud retain their source values.

## Method

For each context coordinate, request POWER community SB daily T2M_MIN, T2M_MAX, PRECTOTCORR, RH2M and WS2M for 1991-01-01 through 2020-12-31. For each calendar month of each year, average the daily values, except sum daily precipitation (mm/day) to obtain the monthly total. Average those 30 monthly values for each calendar month; divide humidity by 100. This equally weights each year, including leap-year Februaries, and retains mean daily extremes rather than a single extreme in the entire month or climatological period. POWER monthly and climatology T2M_MIN/T2M_MAX are period extremes and cannot directly supply mean daily minima/maxima.

Request monthly CLOUD_AMT for 2001 through 2020 and average each calendar month across those 20 years; divide by 100. This baseline begins in 2001 for the CERES SYN1deg cloud source. Daily meteorology is in local solar time, temperatures and wind are at 2 m. Store two decimal places for temperatures, wind and precipitation, and four for fractions. Every expected day and cloud month was checked for missing values or POWER's -999 sentinel before writing.

## Verification

POWER's separate climatology endpoint was used for an independent aggregate comparison: all eight January humidity values agree to four decimal places, wind agrees within 0.01 m/s, and precipitation sums differ by at most 0.14 mm after multiplying the endpoint's rounded daily rate by 31. For every site and month, 2001–2020 cloud fractions agree within 0.0001 with the climatology endpoint. The largest precipitation difference is consistent with the rate being rounded to 0.01 mm/day.

## Sources and use

- [POWER daily API](https://power.larc.nasa.gov/docs/services/api/temporal/daily/) and [monthly API](https://power.larc.nasa.gov/docs/services/api/temporal/monthly/).
- [POWER source and grid explanation](https://power.larc.nasa.gov/docs/faqs/data/); [CERES cloud source](https://power.larc.nasa.gov/docs/methodology/data/sources_clds_aerosols/).
- [NASA's Earth science data policy](https://wiki.earthdata.nasa.gov/spaces/ESDSWG/pages/378738424/A+Practical+Guide+for+Open+Free+FAIR+NASA+Earth+Science+Data+Products) states its commitment to full and open sharing; [POWER's citation guidance](https://power.larc.nasa.gov/docs/referencing/) requests acknowledgment of POWER and its data sources.

## Use in the house scene

The yearly weather chart, weather controls, thermal view, exterior finish, staffage, daily phenology, and house-local export use the same site reference. A house's site weather remains fixed when an export selects a different station for thermal comparison. Weather controls model conditions around the published normal periods. The civil year selects dates and solar position.

The repo-managed runtime validated all eight site coordinates and source ranges against the schema, tested elevation correction across all monthly temperature fields, and verified a Douro export used the published site wind series. The weather, garden, camera, site geometry, and projection checks all passed. In the Lavaux January check with a −3 K anomaly, the selected normal produces 0.512 m of modeled snow and 3.11 mm of precipitation for the sample day. Overriding snow to zero reveals the damp surface. Overriding rain as well reveals the dry finish.
