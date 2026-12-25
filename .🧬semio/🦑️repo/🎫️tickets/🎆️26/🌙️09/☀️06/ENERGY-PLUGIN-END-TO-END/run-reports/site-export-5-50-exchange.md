# Energy browser acceptance

9 of 9 checks passed, 0 failed, 0 missing at http://127.0.0.1:53106/?plugin=energy.

| scenario | check | result | detail |
| --- | --- | --- | --- |
| boot | ready | pass | shell ready with a mounted surface |
| boot | model window | pass | window:["energy:s.energy.model@1/*#editor:1","energy.model.3d"], window:["energy:s.energy.model@1/*#editor:1","framework.window.table"] |
| boot | warm ready | pass |  |
| exchange | export offered | pass | 1, 2, 3, 4, 5, 6, 7, 8, 1, 2, 3, 4, 5, 6, 7, 1, 2, 3, 4, 5, 6, 7, 8, 9, Set Terminology…, 1, 2, 3, 4, 5, 6, 7, 8, 9, Set drawing height…, Clear Selection, Select All, Set Selection Mode…, Set Granularity…, Load example…, Select weather artifact…, Clear weather artifact, Set surface property…, Set wi |
| exchange | open file offered | pass | File menu |
| exchange | export asks for the format | pass |  |
| exchange | export downloads a file | pass | BESTEST-600.json |
| exchange | export is not empty | pass | 13992 bytes |
| console | no console errors | pass | 0 errors, first: none |

| measure | value |
| --- | --- |
| cold boot | 3859 ms |
| after boot page script heap | 63 MiB |
| after boot browser resident | 1805 MiB |
| after boot largest browser process | 1480 MiB |
| warm boot | 3206 ms |

## Console errors (0)

