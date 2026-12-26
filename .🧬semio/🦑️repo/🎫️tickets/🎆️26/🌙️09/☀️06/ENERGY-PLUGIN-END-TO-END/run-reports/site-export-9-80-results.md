# Energy browser acceptance

46 of 72 checks passed, 26 failed, 0 missing at http://127.0.0.1:55308/?plugin=energy.

| scenario | check | result | detail |
| --- | --- | --- | --- |
| boot | ready | pass | shell ready with a mounted surface |
| boot | model window | pass | window:["energy:s.energy.model@1/*#editor:1","energy.model.3d"], window:["energy:s.energy.model@1/*#editor:1","framework.window.table"] |
| boot | warm ready | pass |  |
| results | 600 loaded | pass |  |
| results | results tab | pass |  |
| results | empty state | pass |  |
| results | annual run | pass |  |
| results | banner names the weather | pass |  |
| results | section summary selectable | pass |  |
| results | section summary table | pass | Annual energy summary: 11 rows |
| results | section monthly selectable | pass |  |
| results | section monthly table | pass | Annual energy summary: 11 rows |
| results | section monthly chart | FAIL |  |
| results | section electricity selectable | pass |  |
| results | section electricity table | pass | Annual energy summary: 11 rows |
| results | section electricityMonthly selectable | pass |  |
| results | section electricityMonthly table | pass | Annual energy summary: 11 rows |
| results | section hourly selectable | pass |  |
| results | section hourly table | pass | Annual energy summary: 11 rows |
| results | section hourly chart | FAIL |  |
| results | section duration selectable | pass |  |
| results | section duration table | pass | Annual energy summary: 11 rows |
| results | section duration chart | FAIL |  |
| results | section balance selectable | pass |  |
| results | section balance table | pass | Annual energy summary: 11 rows |
| results | section peaks selectable | pass |  |
| results | section peaks table | pass | Annual energy summary: 11 rows |
| results | section comfort selectable | pass |  |
| results | section comfort table | pass | Annual energy summary: 11 rows |
| results | section comparison selectable | pass |  |
| results | section comparison table | pass | Annual energy summary: 11 rows |
| results | section notes selectable | pass |  |
| results | section notes table | pass | Annual energy summary: 11 rows |
| results | section prices selectable | pass |  |
| results | section prices inputs | FAIL |  |
| results | section factors selectable | pass |  |
| results | section factors inputs | FAIL |  |
| results | section environment selectable | pass |  |
| results | section environment table | pass | Annual energy summary: 11 rows |
| results | series offered | FAIL |  |
| results | series selection shown | FAIL |  |
| results | period Month | FAIL | 11 rows, expected 31 |
| results | period Week | FAIL | 11 rows, expected 7 |
| results | period Day | FAIL | 11 rows, expected 24 |
| results | period Whole run | FAIL | 11 rows, expected 12 |
| results | next period moves | FAIL |  |
| results | building and zones offered | FAIL |  |
| results | zone series offered | FAIL |  |
| results | duration curve falls | FAIL | 89.8 124.5 36.5 36.5 89.8 124.5 36.5 250.8 – – – |
| results | prices typed | FAIL |  |
| results | cost holds twelve monthly charges | FAIL | no cost row |
| results | preset applied | FAIL |  |
| results | preset value and source | FAIL |  |
| results | missing factors named | FAIL |  |
| results | primary energy shown | FAIL | undefined / Site energy consumption incl. ideal loads (EUI basis) ; 12041 ; 250.8 |
| results | factor table totals | pass |  |
| results | export summaryCsv | pass | energy-summary.csv |
| results | export seriesCsv | pass | energy-hourly.csv |
| results | export report | pass | energy-report.html |
| results | summary CSV sections | pass |  |
| results | summary CSV states the shown figure | pass | 12041 against 12041 |
| results | hourly CSV holds a year | pass | 8760 rows, Hour,Date,Hour ending,Heating load [W],Cooling load [W] |
| results | Ideal-loads heating hours add up to the summary | pass | 4311.6 kWh against 4312 |
| results | Ideal-loads cooling hours add up to the summary | pass | 5977.1 kWh against 5977 |
| results | HTML report | pass | {"language":"en","title":"Energy simulation report","captions":["Ignored or approximated model content","Annual energy summary","Monthly energy by end use","Annual electricity balance","Monthly electricity balance","Peaks (hourly means)","Comfort and unmet hours (all run hours)","Primary energy and  |
| results | first run kept | FAIL | Item/Value [kWh unless stated]/Per floor area [per m²] |
| results | 900 loaded | pass |  |
| results | second annual run | pass |  |
| results | two kept runs | FAIL |  |
| results | kept runs differ by the model | FAIL |  |
| results | outdated banner | FAIL |  |
| console | no console errors | FAIL | 21 errors, first: undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority [] |

| measure | value |
| --- | --- |
| cold boot | 4022 ms |
| after boot page script heap | 70 MiB |
| after boot browser resident | 1872 MiB |
| after boot largest browser process | 1540 MiB |
| warm boot | 2913 ms |
| rows of the zone after ready | 1616 ms |

## Console errors (21)

- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
- undeclared refusal plugin.internal: window config emission requires one exact captured ViewModel window authority []
