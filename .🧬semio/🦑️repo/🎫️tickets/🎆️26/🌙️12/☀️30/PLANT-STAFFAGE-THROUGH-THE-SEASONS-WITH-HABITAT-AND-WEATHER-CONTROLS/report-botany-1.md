# 🌱️ botany-1: eleven habitat files

## What

`🌱️habitat/🔣️.json` for common-ash, japanese-cherry, european-beech, english-oak, norway-maple, field-maple, sycamore-maple, japanese-maple, horse-chestnut, red-oak, small-leaved-lime.

Generators: `scripts/botany-1/first.py`, `second.py` (`common.py`, `rings.py`, `extra.py`). Re-running them overwrites the eleven files, so hand edits must go into the generators or the generators be dropped.

## Proof

- `node 🔨️modules/🌸️phenology/🩺️check/🟦️.ts --asset <the eleven>`: 11 pass, 0 fail.
- `scripts/botany-1/check.py` (`.venv` python): jsonschema and shapely ring validity, stage and reference ids: 11 OK.
- `scripts/botany-1/probe.ts` (fixture stations): Rome, Atlanta and Tokyo leaf out in spring, Sydney in local spring, Singapore never breaks dormancy.

## Choices and open points

- Bud swell has a fallback for mild winters without enough chill days: day longer than 12.25 h and seven-day mean above 6 °C.
- Observation windows are approximate network means recalled from DWD, PEP725 and USA-NPN. No data was downloaded, so they should be checked against the datasets.
- Cherry flowering windows in Europe are inferred from the NPS timing of Kwanzan relative to Yoshino, not from a European record.
- Reference URLs were written from knowledge and not opened. The two WorldCat links are search pages.
- Region rings are hand-drawn coarse outlines following the named chorologies, not digitised from EUFORGEN or Caudullo et al. data.
- `precipitationMm` lower limits were set to 500 mm for most species (600 mm for Japanese maple) so that trees grown in Berlin are not rated too dry there.
- Japanese maple in Berlin is rated marginal for rain (533 of 600 mm).
- Tropical stations stay at the first stage (dormant), which the suitability verdict has to explain.
