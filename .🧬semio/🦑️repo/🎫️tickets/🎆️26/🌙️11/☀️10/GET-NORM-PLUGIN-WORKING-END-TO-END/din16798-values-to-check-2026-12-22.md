# DIN EN 16798: values to compare with the printed standard

Only values met during this recovery; this is not an audit of the whole norm. "Seen in" names what I could read. EN = EN 16798-1:2019, DE = DIN EN 16798-1:2022-03 with National Annex.

## No readable source: these decide something
| Value | Clause to open | Depends on it | State |
|---|---|---|---|
| Unoccupied dwelling, 0.10 to 0.15 l/(s·m²) | EN Annex B, B.3.2.5 (check the clause number too) | live `din16798-1.vent.unoccupied.*` for dwellings; held patch 03 (shutdown test, 10 cases) | registry rows `ndp.en16798-1.unoccupied.residential-min` / `-max`, unverified; the check reports `unverifiedBasis` |
| Unoccupied, not a dwelling: at least 0.15 l/(s·m²), or one zone volume within 2 h before occupancy | EN Annex B, B.3.1.5 | live `din16798-1.vent.unoccupied.*` for other uses | hard-coded, still pass or fail, no source in the code |
| CO₂ emission 20 l/h per person, all uses | EN Annex B, Tables B.9 and B.12 with notes | live: Method 2 airflow in `din16798-1.vent.*`; `din16798-3.capacity.*` with a recorded ventilation effectiveness | registry row `ndp.en16798-1.co2-emission.person`, EN side unverified; results report `unverifiedBasis` |
| The same 20 l/h under the German annex | DE National Annex, Table NA.9 | the same checks, German annex, not dwellings | same row, German side unverified |
| CO₂ emission 20 l/h per person, living room | EN Annex B, note to Table B.12 | held patch 02 | patch 01 gives no Method 2 airflow for dwellings; patch 02 brings it back |
| CO₂ emission 13.6 l/h per person, bedroom | same note | same | only in held patch 02 |
| Floor area per person: office 10, meeting 2, classroom 2, shop 7 m² | EN Annex B, occupancy table | `din16798-1.occupancy.*` (information only) | already unverified in the registry |

## Seen only in a document that quotes the standard
| Value | Clause to open | Seen in | Depends on it |
|---|---|---|---|
| Building emissions 0.7 (low) / 1.4 (not low) l/(s·m²), category II | DE Table NA.7 | planning document of a school project | `din16798-1.vent.*`, Method 1, and large dwellings in patch 01 |
| Dwelling supply 3.5/2.5/1.5 l/s per person + 0.25/0.15/0.1 l/(s·m²); 10/7/4 l/s per person | EN Table B.11 | European Commission guide (Level(s) 4.1) | `din16798-1.vent.*` for dwellings, Methods 1 and 3 |
| CO₂ above outdoors, living 550/800/1350/1350, bedroom 380/550/950/950 ppm | EN Table B.12 | corrigendum to a journal review; REHVA Journal for bedrooms I to III | `din16798-1.co2.*` for dwellings, patch 01 |

## No clause of the standard found
| Value | Clause to open | Depends on it |
|---|---|---|
| SFP 7 up to 6500 W/(m³/s); the class may have no upper limit | EN 16798-3 §9.5, class table | `din16798-3.sfp.*` for class 7; unverified row `ndp.en16798-3.sfp.class-7-max` |
| SFP 0 to 6: 300, 500, 750, 1250, 2000, 3000, 4500 W/(m³/s) | the same table | `din16798-3.sfp.*`; still hard-coded, still pass or fail |

Own assumptions since today, never to be marked verified. If the print gives a value, replace the row by a norm row:
| Assumption | Look in |
|---|---|
| Night setback at least 4 K (office, meeting, classroom), 3 K (dwelling), 2 K (other) | EN 16798-5-1, anywhere |
| Heat recovery at least 0.73, from Regulation (EU) No 1253/2014 | EN 16798-3, heat recovery |
| Supply filter by outdoor air class alone; ODA4 | EN 16798-3, table of filtration by ODA and SUP class |

## Inspection, DIN EN 16798-17 (no limits, but clause and wording)
| Point | Clause to open | Depends on it |
|---|---|---|
| Specific fan power = power / larger of supply and extract airflow | §§6.2, 6.4.2.3; CEN/TR 16798-18 §6 | VE-30, `din16798-17.inspected-sfp.*` |
| Observations on the air handling unit | §§6.4.2.3, 7.4.6 | VE-48, `din16798-17.ahu-observation.*` |
| Whether ductwork and filter details may be recorded under Method 2 | §7.4.6, Table 3 | VE-37, VE-39, VE-42 |
| Whether anything requires recording the distribution scope separately | §1, §8 | VE-28, left out (4 fields) |

## Once a value is confirmed
Exact questions for the held patches 02 and 03: `norm-din16798-2026-12-22.md`, "Needed to decide patches 02 and 03".

1. Registry rows: enter edition, evidence and `verified` for the EN side in `🔖️ndp/🔣️.json`, and `.ver_en()` in the generated table. The dwelling check then gives pass or fail again; the test `residential_example_evaluates_unoccupied_airflow_separately` must be changed with it.
2. Then apply patch 03 (dwelling rate) or patch 02 (emission rates, after patch 01). Patch 02 reads both rates from the registry; add the bedroom row from `din16798-registry-rows-2026-12-22.json` first.
3. For the 20 l/h, also change the expectations in `limit_concentration_airflow_stays_unverified_until_the_co2_emission_is_confirmed`.

## Clauses to confirm, added with the trace rows
- EN 16798-7:2017 B.3.3.15 for the n50 row and §6.4.3 for the infiltration row (only the headings were read).
- EN 16798-7:2017: does any clause cover cellar ventilation? The contents list names none.
- EN 16798-1:2019 B.2.2: does the adaptive model require a room without mechanical cooling?
- DIN EN 16798-1:2022-03, NA.4.1.1 to NA.4.1.3: does the German comfort band (22 to 26 °C between 16 and 32 °C outdoors, ±2 K) run over the hourly outdoor mean, as the program assumes, or over the running mean?
- DIN EN 16798-1:2022-03, NA.1 with NA.4.1.1 to NA.4.1.3: does the hourly assessment also apply to mechanically cooled rooms? Decides the German column of the planned cooling field (`din16798-mechanical-cooling.py`).
- EN 16798-1 Annex B: the CO₂ emission per person that Method 2 dilutes. The registry uses 20 l/h. Until it is confirmed, too little air against this demand stays unverified; below 4 l/s per person it fails.

## Since 23 December: every table value has a registry row
The rows with status, table and page are in `din16798-registry-rows-2026-12-22.json`. Still to open in print: EN Tables B.2, B.3, B.6, B.7, B.9 to B.12, B.16, B.18, B.20; DE Tables NA.7, NA.9, NA.10, NA.11; the SFP class table (2017 and 2025) and Table 19 of EN 16798-3. Also DE Tables NA.2 to NA.6, NA.4.1.2, NA.4.1.3 and NA.5.1.1: read only in an excerpt republished by a reseller (normsplash.com), so not confirmed. And whether the PMV and PPD limits are strict ("<" in that excerpt; the program follows it).
