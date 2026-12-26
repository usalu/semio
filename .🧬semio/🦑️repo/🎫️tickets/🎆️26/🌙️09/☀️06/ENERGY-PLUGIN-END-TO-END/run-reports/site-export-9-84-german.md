# Energy browser acceptance

29 of 32 checks passed, 3 failed, 0 missing at http://127.0.0.1:56304/?plugin=energy.

| scenario | check | result | detail |
| --- | --- | --- | --- |
| boot | ready | pass | shell ready with a mounted surface |
| boot | model window | pass | window:["energy:s.energy.model@1/*#editor:1","energy.model.3d"], window:["energy:s.energy.model@1/*#editor:1","framework.window.table"] |
| boot | warm ready | pass |  |
| german | switch to German | pass |  |
| german | inspector of a zone | pass |  |
| german | inspector of a surface | pass |  |
| german | inspector of a fenestration | pass |  |
| german | window tabs | pass |  |
| german | typed drawing command in German | FAIL |  |
| german | annual run | pass |  |
| german | results tab | pass |  |
| german | section Jahresübersicht | pass |  |
| german | decimal comma | pass |  |
| german | section Monatsverbrauch | pass |  |
| german | section Strombilanz | pass |  |
| german | section Monatsbilanz Strom | pass |  |
| german | section Stundenwerte | pass |  |
| german | trace options in German | pass |  |
| german | span options in German | pass |  |
| german | zone options in German | pass |  |
| german | section Jahresdauerlinie | pass |  |
| german | section Zonen-Wärmebilanz | pass |  |
| german | section Spitzen | pass |  |
| german | section Behaglichkeitsstunden | pass |  |
| german | section Laufvergleich | pass |  |
| german | section Ignoriert und angenähert | pass |  |
| german | section Energiepreise | pass |  |
| german | section Primärenergie- und Emissionsfaktoren | pass |  |
| german | section Primärenergie und Emissionen | pass |  |
| german | texts inspected | pass | 5234 texts |
| german | no English or raw keys | FAIL | 29: tree: Simulation starten ; tree: Sonne, direkt normal / diffus horizontal: 1978 / 556 kWh/m² ; commands: Schließen: Der Vorgang wurde abgelehnt (energy.gesture.too-few-points): Ein Grundriss braucht mindestens drei Punkte. ; commands: Benennt eine thermische Zone um; Zonennamen sind der Schlüsse |
| console | no console errors | FAIL | 14 errors, first: undeclared refusal energy.gesture.too-few-points: Ein Grundriss braucht mindestens drei Punkte. [] |

| measure | value |
| --- | --- |
| cold boot | 3909 ms |
| after boot page script heap | 53 MiB |
| after boot browser resident | 1514 MiB |
| after boot largest browser process | 1208 MiB |
| warm boot | 3576 ms |

## Console errors (14)

- undeclared refusal energy.gesture.too-few-points: Ein Grundriss braucht mindestens drei Punkte. []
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
