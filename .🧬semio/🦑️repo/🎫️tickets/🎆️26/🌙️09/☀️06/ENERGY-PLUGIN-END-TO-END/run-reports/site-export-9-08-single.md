# Energy browser acceptance

8 of 8 checks passed, 0 failed, 0 missing at http://127.0.0.1:56649/?plugin=energy.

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
| cold boot | 6928 ms |
| after boot page script heap | 68 MiB |
| after boot browser resident | 430 MiB |
| after boot largest browser process | 239 MiB |
| warm boot | 4090 ms |

## Console errors (0)

