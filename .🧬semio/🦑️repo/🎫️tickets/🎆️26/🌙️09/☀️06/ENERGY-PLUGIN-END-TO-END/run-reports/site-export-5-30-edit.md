# Energy browser acceptance

4 of 5 checks passed, 1 failed, 0 missing at http://127.0.0.1:52949/?plugin=energy.

| scenario | check | result | detail |
| --- | --- | --- | --- |
| boot | ready | pass | shell ready with a mounted surface |
| boot | model window | pass | window:["energy:s.energy.model@1/*#editor:1","energy.model.3d"], window:["energy:s.energy.model@1/*#editor:1","framework.window.table"] |
| boot | warm ready | pass |  |
| edit | zone selected | FAIL | no tree row opened a zone form |
| console | no console errors | pass | 0 errors, first: none |

| measure | value |
| --- | --- |
| cold boot | 3778 ms |
| after boot page script heap | 42 MiB |
| after boot browser resident | 1830 MiB |
| after boot largest browser process | 1508 MiB |
| warm boot | 3616 ms |

## Console errors (0)

