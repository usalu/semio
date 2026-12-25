# Energy browser acceptance

9 of 11 checks passed, 2 failed, 0 missing at http://127.0.0.1:55340/?plugin=energy.

| scenario | check | result | detail |
| --- | --- | --- | --- |
| boot | ready | pass | shell ready with a mounted surface |
| boot | model window | pass | window:["energy:s.energy.model@1/*#editor:1","energy.model.3d"], window:["energy:s.energy.model@1/*#editor:1","framework.window.table"] |
| boot | warm ready | pass |  |
| site | boots | pass |  |
| site | a service worker controls the page | pass |  |
| site | folders carry content hashes | pass | /🔌️plugin-modules.52ba2e91aea7c6cf/ /renderer-modules.669a7e8bb6c34cb8/ /🖼️assets.15d3034b20842352/ /🧶️bundles.a1901993c3002532/ |
| site | the example is still there after a reload | FAIL |  |
| site | zone selected | FAIL | no zone |
| site | a broken file is said and offers to try again | pass |  |
| site | it starts after trying again | pass |  |
| console | no console errors | pass | 0 errors, first: none |

| measure | value |
| --- | --- |
| cold boot | 3580 ms |
| after boot page script heap | 69 MiB |
| after boot browser resident | 1873 MiB |
| after boot largest browser process | 1554 MiB |
| warm boot | 2950 ms |

## Console errors (0)

