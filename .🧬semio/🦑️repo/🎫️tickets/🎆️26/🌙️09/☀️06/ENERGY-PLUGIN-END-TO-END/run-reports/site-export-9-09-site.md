# Energy browser acceptance

14 of 15 checks passed, 0 failed, 1 missing at http://127.0.0.1:56720/?plugin=energy.

| scenario | check | result | detail |
| --- | --- | --- | --- |
| boot | ready | pass | shell ready with a mounted surface |
| boot | model window | pass | window:["energy:s.energy.model@1/*#editor:1","energy.model.3d"], window:["energy:s.energy.model@1/*#editor:1","framework.window.table"] |
| boot | warm ready | pass |  |
| site | boots | pass |  |
| site | a service worker controls the page | pass |  |
| site | folders carry content hashes | pass | /🔌️plugin-modules.51a2694c115e0be4/ /renderer-modules.669a7e8bb6c34cb8/ /🖼️assets.15d3034b20842352/ /🧶️bundles.d715f904f02130ca/ |
| site | the example is still there after a reload | pass |  |
| site | a click on a zone row selects it | missing | only the second click showed its form |
| site | zone selected | pass | Zone · 129.60 m³ Zone |
| site | edit applies | pass |  |
| site | the edit survives a reload | pass |  |
| site | undo after a reload | pass |  |
| site | a broken file is said and offers to try again | pass |  |
| site | it starts after trying again | pass |  |
| console | no console errors | pass | 0 errors, first: none |

| measure | value |
| --- | --- |
| cold boot | 3546 ms |
| after boot page script heap | 70 MiB |
| after boot browser resident | 1882 MiB |
| after boot largest browser process | 1559 MiB |
| warm boot | 3064 ms |
| rows of the zone after ready | 908 ms |

## Console errors (0)

