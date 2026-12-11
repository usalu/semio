# EN 1990 Annex A2 bridge weather combinations

## Scope and evidence

The European Commission Joint Research Centre [bridge design presentation](https://eurocodes.jrc.ec.europa.eu/sites/default/files/2022-06/D1.6Denton.pdf#page=73) reproduces the first-generation Annex A2 combination guidance: A2.2.2(3) permits omitting snow or wind combinations with road traffic braking/acceleration or centrifugal loads (gr2), footway/cycle-track loads (gr3), and crowds (gr4); A2.2.2(6) makes wind/thermal simultaneous consideration dependent on local climate and applicable specification. [EN 1990:2002/A1:2005](https://www.iteh.eu/catalog/standards/cen/d16479d3-a29c-46f9-971c-4257100420b4/en-1990-2002-a1-2005?reviews=true) identifies the edition and Annex A2. The 2023 edition is a separate scope.

## Correction

Previously Context::new selected wind/thermal exclusivity solely from the annex registry. split_exclusive then removed one family from each generated scenario. The authored variable action has id, category, magnitude and group but no persisted climate/project basis selecting this omission. The default now retains both families for EN and DE selections; direct internal selection of exclusivity still exists but no authored workflow claims to document that basis. This preserves the simultaneous scenario, including when a project requires it. It does not assert that every project must use simultaneous weather actions, and it does not change traffic/weather combinations.

The road-traffic omission in A2.2.2(3) is permissive, so automatically removing combinations would lower the generated envelope without project basis. The current generator retains them; project-specific optimisation and a persisted, justified selection remain future work. No numerical bridge verification or full national annex conformance is claimed.

## Verification

A schema-independent TSV fixture supplies EN and DE cases to the Rust generator test and to verify-en1990-bridge-weather.py, which uses independent SQLite action matching. The generator test covers default simultaneous actions, explicit exclusivity, and the traffic wind cap. SQLite validates fixture interpretation, not the Rust executable; native Rust execution must still succeed through repository admission.

The independent SQLite execution passed both fixture rows. The repository native test request did not return and was cancelled; no native pass is claimed.
