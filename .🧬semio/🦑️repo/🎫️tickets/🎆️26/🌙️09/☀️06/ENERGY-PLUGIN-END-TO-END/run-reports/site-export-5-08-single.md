# Energy browser acceptance

8 of 8 checks passed, 0 failed, 0 missing at http://127.0.0.1:55254/?plugin=energy.

| scenario | check | result | detail |
| --- | --- | --- | --- |
| boot | ready | pass | shell ready with a mounted surface |
| boot | model window | pass | window:["energy:s.energy.model@1/*#editor:1","energy.model.3d"], window:["energy:s.energy.model@1/*#editor:1","framework.window.table"] |
| boot | warm ready | pass |  |
| single-host | boots | pass |  |
| single-host | no request to another host | pass |  |
| single-host | no failing request | pass |  |
| single-host | an example is open | pass | tree rows |
| console | no console errors | pass | 0 errors, first: none |

| measure | value |
| --- | --- |
| cold boot | 3592 ms |
| after boot page script heap | 41 MiB |
| after boot browser resident | 1860 MiB |
| after boot largest browser process | 1535 MiB |
| warm boot | 2681 ms |

## Console errors (0)

