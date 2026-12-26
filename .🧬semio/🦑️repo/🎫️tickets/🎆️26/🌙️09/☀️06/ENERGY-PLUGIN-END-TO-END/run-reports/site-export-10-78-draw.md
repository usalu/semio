# Energy browser acceptance

8 of 10 checks passed, 2 failed, 0 missing at http://127.0.0.1:62497/?plugin=energy.

| scenario | check | result | detail |
| --- | --- | --- | --- |
| boot | ready | pass | shell ready with a mounted surface |
| boot | model window | pass | window:["energy:s.energy.model@1/*#editor:1","energy.model.3d"], window:["energy:s.energy.model@1/*#editor:1","framework.window.table"] |
| boot | warm ready | pass |  |
| draw | 600 loaded | pass |  |
| draw | camera fits the drawing area | pass |  |
| draw | key z arms draw zone | pass | no cursor mark in the preview |
| draw | camera projection agrees with the working plane | FAIL | [10.8,-0.5,0] |
| draw | rectangle previews while dragging | pass | 14 marks |
| draw | drag draws a zone | FAIL |  |
| console | no console errors | pass | 0 errors, first: none |

| measure | value |
| --- | --- |
| cold boot | 3647 ms |
| after boot page script heap | 61 MiB |
| after boot browser resident | 1856 MiB |
| after boot largest browser process | 1527 MiB |
| warm boot | 2776 ms |

## Console errors (0)

