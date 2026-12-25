# Crate source limits (energy component), 2026-12-23 late evening

A crate over its limit is refused before cargo runs. The default limit is 262,144 bytes, 32 files, 4,000 active lines; crates with an approved row in `storage.sourceBoundary.unitLimits` (repo caching `🔣️policy.json`, 24 rows) use that row, marked "own row" below. No energy crate has a row.

Method: `🧭️crate-limits.ts` calls the repository's own crate reader and counter with default features, run as `repo tools exec --light bun` in ten groups on the live tree. 987 crates: the dependency rows of `semio-hub-energy-component` in `🌎️hub/Cargo.lock` plus every energy crate. The tree was being edited (splits under way), so repeat the run after the splits. `🧭️selection` is not in this run. energy-editor later measured it (memory failure not reproduced): 9 files, 55,635 bytes, 975 lines with `📐️geometry` and `🏗️building` read from the gestures folder; the package does not build until those two move.

## Not ours, over their limit in the build (these refuse the component build)

None.

## Energy crates over 100 % (build column: refuses the component; test column: refuses only its test build)

| crate | build | counts (build) | limit used | test | limit used (test) |
| --- | --- | --- | --- | --- | --- |
| em-editor-edit | 103 % | 235741 B, 33 f, 3849 l | default 262144/32/4000 | 134 % | default 262144/32/4000 |
| em-mut-window-layer | 128 % | 59101 B, 41 f, 1214 l | default 262144/32/4000 | 128 % | default 262144/32/4000 |
| em-native-mutations | 88 % | 216174 B, 28 f, 1840 l | default 262144/32/4000 | 122 % | default 262144/32/4000 |
| em-editor | 52 % | 137424 B, 15 f, 1767 l | default 262144/32/4000 | 113 % | default 262144/32/4000 |
| em-mut-zone | 94 % | 46576 B, 30 f, 938 l | default 262144/32/4000 | 112 % | default 262144/32/4000 |
| em-mut-model | 84 % | 50368 B, 27 f, 875 l | default 262144/32/4000 | 109 % | default 262144/32/4000 |
| em-mut-glazing | 91 % | 45274 B, 29 f, 873 l | default 262144/32/4000 | 109 % | default 262144/32/4000 |
| em-mut-solar-thermal | 91 % | 43805 B, 29 f, 853 l | default 262144/32/4000 | 106 % | default 262144/32/4000 |
| em-mut-thermostat | 91 % | 51027 B, 29 f, 941 l | default 262144/32/4000 | 103 % | default 262144/32/4000 |
| em-mut-construction | 78 % | 38385 B, 25 f, 771 l | default 262144/32/4000 | 103 % | default 262144/32/4000 |

## Energy crates between 80 % and 100 %

| crate | build | counts (build) | limit used | test | limit used (test) |
| --- | --- | --- | --- | --- | --- |
| em-viewer | 69 % | 78053 B, 22 f, 1262 l | default 262144/32/4000 | 97 % | default 262144/32/4000 |
| em-session | 73 % | 192090 B, 8 f, 2580 l | default 262144/32/4000 | 96 % | default 262144/32/4000 |
| em-session | 73 % | 192090 B, 8 f, 2580 l | default 262144/32/4000 | 96 % | default 262144/32/4000 |
| em-mut-pv-system | 78 % | 35795 B, 25 f, 732 l | default 262144/32/4000 | 94 % | default 262144/32/4000 |
| em-mut-people-gain | 78 % | 41294 B, 25 f, 813 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-load-center | 91 % | 45738 B, 29 f, 878 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-leakage | 91 % | 47682 B, 29 f, 885 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-material | 91 % | 42532 B, 29 f, 902 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-zone-equipment | 91 % | 43298 B, 29 f, 878 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-setpoint | 66 % | 37358 B, 21 f, 703 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-humidistat | 91 % | 51557 B, 29 f, 939 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-equipment-gain | 91 % | 44719 B, 29 f, 882 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-battery | 78 % | 35916 B, 25 f, 736 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| pe-engine-sim | 83 % | 188425 B, 11 f, 3307 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-ventilation | 91 % | 47879 B, 29 f, 907 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-year-schedule | 78 % | 45953 B, 25 f, 819 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-window-layer-optics | 78 % | 38738 B, 25 f, 580 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-infiltration | 91 % | 47127 B, 29 f, 956 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-mut-day-schedule | 66 % | 37784 B, 21 f, 711 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| em-export | 72 % | 175793 B, 23 f, 2199 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| em-mut-boundary | 66 % | 32698 B, 21 f, 639 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| em-mut-shading | 66 % | 32268 B, 21 f, 643 l | default 262144/32/4000 | 84 % | default 262144/32/4000 |
| em-import | 83 % | 190924 B, 19 f, 3313 l | default 262144/32/4000 | 0 % | default 262144/32/4000 |
| em-mut-space-list | 66 % | 29205 B, 21 f, 627 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| em-mut-air-loop | 66 % | 32998 B, 21 f, 667 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| em-mut-enclosure | 66 % | 30542 B, 21 f, 627 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| em-mut-ideal-loads | 66 % | 37379 B, 21 f, 711 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |

## Not ours, over only in the test build (do not touch the component build)

| crate | build | counts (build) | limit used | test | limit used (test) |
| --- | --- | --- | --- | --- | --- |
| semio-s-artifact-stdio-xlsx-base-calculation | 89 % | 499471 B, 64 f, 9512 l | own row 589824/72/11264 | 240 % | default 262144/32/4000 |
| semio-framework-replication-retained | 95 % | 248909 B, 10 f, 2412 l | default 262144/32/4000 | 158 % | default 262144/32/4000 |
| semio-plugin-reactor-lifecycle | 90 % | 223618 B, 12 f, 3584 l | default 262144/32/4000 | 117 % | default 262144/32/4000 |
| semio-framework-value-native-receiver-protocol | 70 % | 182638 B, 4 f, 1046 l | default 262144/32/4000 | 115 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-base-mutations | 91 % | 290415 B, 31 f, 4172 l | own row 327680/36/4608 | 114 % | default 262144/32/4000 |
| semio-plugin-document-media | 99 % | 260218 B, 13 f, 3506 l | default 262144/32/4000 | 111 % | default 262144/32/4000 |
| semio-plugin-decl-views | 99 % | 260172 B, 27 f, 3324 l | default 262144/32/4000 | 111 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-base | 95 % | 243855 B, 23 f, 3806 l | default 262144/32/4000 | 110 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-base | 95 % | 243855 B, 23 f, 3806 l | default 262144/32/4000 | 110 % | default 262144/32/4000 |
| semio-framework-manifest-app-surface | 64 % | 129036 B, 15 f, 2574 l | default 262144/32/4000 | 108 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-base-vocabulary | 93 % | 217965 B, 24 f, 4286 l | own row 262144/32/4608 | 107 % | default 262144/32/4000 |
| semio-plugin-reactor-turn | 94 % | 245501 B, 20 f, 3303 l | default 262144/32/4000 | 107 % | default 262144/32/4000 |
| semio-framework-value-native-encoding | 75 % | 196493 B, 15 f, 921 l | default 262144/32/4000 | 106 % | default 262144/32/4000 |
| semio-framework-pack-record-retained | 68 % | 179105 B, 10 f, 2144 l | default 262144/32/4000 | 106 % | default 262144/32/4000 |
| semio-framework-mesh-engine | 89 % | 207297 B, 14 f, 3543 l | default 262144/32/4000 | 106 % | default 262144/32/4000 |
| semio-framework-3d-brep-curve | 78 % | 150190 B, 9 f, 3126 l | default 262144/32/4000 | 106 % | default 262144/32/4000 |
| semio-framework-replication-history | 99 % | 260353 B, 16 f, 2822 l | default 262144/32/4000 | 105 % | default 262144/32/4000 |
| semio-os-store-codec-registry | 87 % | 226832 B, 18 f, 2829 l | default 262144/32/4000 | 105 % | default 262144/32/4000 |
| semio-framework-tool-run | 93 % | 217163 B, 19 f, 3730 l | default 262144/32/4000 | 102 % | default 262144/32/4000 |
| semio-plugin-runtime-ops | 90 % | 236875 B, 9 f, 1834 l | default 262144/32/4000 | 102 % | default 262144/32/4000 |
| semio-s-artifact-stdio-contract-editing-details | 60 % | 124254 B, 8 f, 2414 l | default 262144/32/4000 | 102 % | default 262144/32/4000 |
| semio-framework-value-snapshot-projection | 73 % | 192377 B, 11 f, 791 l | default 262144/32/4000 | 101 % | default 262144/32/4000 |
| semio-framework-pack-record-encode-cursor | 58 % | 152049 B, 3 f, 1256 l | default 262144/32/4000 | 101 % | default 262144/32/4000 |

## What each mount step adds

Unmounted `.rs` files (without tests) assigned to the crate that owns their folder, in mount order; only crates that end above 80 %. Growth of existing files by the mount lines is not counted, so these are lower bounds. The step of a file is judged from its path.

| crate | step | +files | +lines | +bytes | crate after this step |
| --- | --- | --- | --- | --- | --- |
| em-editor-edit | now | 33 f | 3849 l | 235741 B | 103 % |
| em-editor-edit | 1c weather | 1 | 124 | 9208 | 106 % |
| em-editor-edit | doors | 1 | 67 | 5376 | 109 % |
| em-editor-edit | 3 hide/isolate | 2 | 213 | 12212 | 116 % |
| em-editor-edit | 4 plan view | 3 | 259 | 16693 | 125 % |
| em-editor-edit | 5 findings | 1 | 53 | 4057 | 128 % |
| em-editor-edit | 8 arrange | 2 | 227 | 14598 | 134 % |
| em-editor-edit | 10 epw binding | 2 | 265 | 18626 | 141 % |
| em-editor-edit | 11 guidance | 1 | 44 | 3110 | 144 % |
| em-editor-edit | 12 month selector | 1 | 69 | 4202 | 147 % |
| em-editor-edit | 13/15 parametric | 2 | 272 | 18088 | 153 % |
| em-import | now | 19 f | 3313 l | 190924 B | 83 % |
| em-import | doors | 3 | 199 | 14261 | 88 % |
| em-mut-model | now | 27 f | 875 l | 50368 B | 84 % |
| em-mut-model | 1c weather | 9 | 102 | 8550 | 112 % |
| em-session | now | 8 f | 2580 l | 192090 B | 73 % |
| em-session | 1c weather | 1 | 43 | 2197 | 74 % |
| em-session | 10 epw binding | 1 | 11 | 684 | 74 % |
| em-session | 13/15 parametric | 2 | 540 | 28246 | 85 % |

## Where to cut `editor-edit` so that all mounts fit

| New crate | Folders | Files and lines now | With all mounts |
| --- | --- | --- | --- |
| model gestures | `🪟️windows/🧊️model/🧵️gestures` (with arrange and doors gestures) | 5 f, 1,103 l | about 8 f, 1,500 l |
| model window | rest of `🪟️windows/🧊️model` | 13 f, 660 l | about 20 f, 1,200 l |
| results window | `🪟️windows/📈️results` | 10 f, 813 l | 12 f, 1,125 l |
| edit mode (stays) | root, simulation, zones, structure, tools, config | 5 f, 500 l | 8 f, 900 l |

All four stay under 32 files and 4,000 lines. Model and gestures together would be at 28 of 32 files, too close. The "with all mounts" figures are estimates from the unmounted files.

## Proposed splits of the mutation crates (a leaf is 4 files, so a family crate holds at most 7 leaves)

| Crate | Split |
| --- | --- |
| em-mut-window-layer | gas leaves (create, delete, rename, change thickness, change type) into a second domain root, as `window-layer-optics` does |
| em-mut-door | done while this ran: `door` 13 files and `door-properties` 25 files |
| em-mut-shw-system (not in this run; measure after its split or mount) | heater leaves apart from draw, mains, ambient, loss and lifecycle |
| em-mut-model | the weather leaves into a `model-weather` root |

Test builds over 100 % count inline test modules: the same splits lower them, otherwise move law tests into `🧪️tests/` targets.

## Every other crate of the closure above 80 % (within its limit)

| crate | build | counts (build) | limit used | test | limit used (test) |
| --- | --- | --- | --- | --- | --- |
| semio-plugin-reactor-jobs | 43 % | 112703 B, 6 f, 1447 l | default 262144/32/4000 | 100 % | default 262144/32/4000 |
| semio-framework-value-native-outcome | 83 % | 217496 B, 13 f, 1154 l | default 262144/32/4000 | 100 % | default 262144/32/4000 |
| semio-plugin-publication-mounted | 71 % | 186667 B, 12 f, 1979 l | default 262144/32/4000 | 100 % | default 262144/32/4000 |
| semio-framework-value-control-contract | 72 % | 189586 B, 14 f, 1131 l | default 262144/32/4000 | 99 % | default 262144/32/4000 |
| semio-os-channel | 99 % | 235482 B, 21 f, 3943 l | default 262144/32/4000 | 0 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-base-worksheet-foundation | 99 % | 249894 B, 19 f, 3966 l | default 262144/32/4000 | 99 % | default 262144/32/4000 |
| semio-os-store-sync-native | 88 % | 179888 B, 13 f, 3506 l | default 262144/32/4000 | 99 % | default 262144/32/4000 |
| semio-os-store-document | 96 % | 252709 B, 16 f, 3422 l | default 262144/32/4000 | 99 % | default 262144/32/4000 |
| semio-plugin-job | 97 % | 253497 B, 11 f, 2977 l | default 262144/32/4000 | 99 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-base-worksheet-edit | 99 % | 258544 B, 13 f, 2230 l | default 262144/32/4000 | 99 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-base-worksheet-foundation | 99 % | 249894 B, 19 f, 3966 l | default 262144/32/4000 | 99 % | default 262144/32/4000 |
| semio-os-store-sync-native | 88 % | 179888 B, 13 f, 3506 l | default 262144/32/4000 | 99 % | default 262144/32/4000 |
| semio-os-store-document | 96 % | 252709 B, 16 f, 3422 l | default 262144/32/4000 | 99 % | default 262144/32/4000 |
| semio-framework-value-native-owned | 88 % | 231429 B, 15 f, 1416 l | default 262144/32/4000 | 99 % | default 262144/32/4000 |
| semio-plugin-window-config | 96 % | 252802 B, 14 f, 2152 l | default 262144/32/4000 | 99 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-base-commands | 91 % | 254655 B, 22 f, 3707 l | own row 294912/32/4096 | 98 % | default 262144/32/4000 |
| semio-framework-value-snapshot-read | 65 % | 170694 B, 8 f, 1576 l | default 262144/32/4000 | 98 % | default 262144/32/4000 |
| semio-framework-dsl-record | 52 % | 135503 B, 13 f, 1744 l | default 262144/32/4000 | 98 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-base-commands | 91 % | 254655 B, 22 f, 3707 l | own row 294912/32/4096 | 98 % | default 262144/32/4000 |
| semio-framework-value-persistent | 54 % | 142725 B, 9 f, 733 l | default 262144/32/4000 | 98 % | default 262144/32/4000 |
| semio-plugin-instance-typed-ops | 98 % | 258118 B, 14 f, 2568 l | default 262144/32/4000 | 98 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-base-retained-inverse | 97 % | 253242 B, 18 f, 3874 l | default 262144/32/4000 | 97 % | default 262144/32/4000 |
| semio-framework-job-worker | 46 % | 119505 B, 13 f, 1520 l | default 262144/32/4000 | 97 % | default 262144/32/4000 |
| semio-plugin-decl-surface | 96 % | 252037 B, 10 f, 3539 l | default 262144/32/4000 | 97 % | default 262144/32/4000 |
| semio-framework-value-paged-text | 55 % | 143350 B, 3 f, 884 l | default 262144/32/4000 | 96 % | default 262144/32/4000 |
| semio-plugin-retained-command-operation | 94 % | 247183 B, 8 f, 1970 l | default 262144/32/4000 | 96 % | default 262144/32/4000 |
| semio-os-store-sync | 68 % | 147969 B, 13 f, 2736 l | default 262144/32/4000 | 96 % | default 262144/32/4000 |
| semio-plugin-instance-jobs | 96 % | 251647 B, 18 f, 2515 l | default 262144/32/4000 | 96 % | default 262144/32/4000 |
| semio-os-store-operation-wire | 73 % | 190796 B, 16 f, 1754 l | default 262144/32/4000 | 96 % | default 262144/32/4000 |
| semio-framework-value-paged-text | 55 % | 143350 B, 3 f, 884 l | default 262144/32/4000 | 96 % | default 262144/32/4000 |
| semio-plugin-retained-command-operation | 94 % | 247183 B, 8 f, 1970 l | default 262144/32/4000 | 96 % | default 262144/32/4000 |
| semio-framework-pack-json-native-input | 96 % | 62592 B, 1 f, 399 l | default 65536/8/1500 | 24 % | default 262144/32/4000 |
| semio-plugin-actor-host | 72 % | 147082 B, 10 f, 2888 l | default 262144/32/4000 | 96 % | default 262144/32/4000 |
| semio-os-store-engine | 96 % | 252103 B, 11 f, 3435 l | default 262144/32/4000 | 96 % | default 262144/32/4000 |
| semio-ui-scene-plane | 73 % | 136626 B, 13 f, 2933 l | default 262144/32/4000 | 95 % | default 262144/32/4000 |
| semio-ui-scene-plane | 73 % | 136626 B, 13 f, 2933 l | default 262144/32/4000 | 95 % | default 262144/32/4000 |
| semio-framework-value-native-clone-engine | 90 % | 235559 B, 14 f, 1312 l | default 262144/32/4000 | 94 % | default 262144/32/4000 |
| semio-framework-replication-causal | 73 % | 192158 B, 14 f, 2690 l | default 262144/32/4000 | 94 % | default 262144/32/4000 |
| semio-os-io | 79 % | 205922 B, 17 f, 2773 l | default 262144/32/4000 | 94 % | default 262144/32/4000 |
| semio-plugin-original-actor-context | 59 % | 153934 B, 7 f, 608 l | default 262144/32/4000 | 94 % | default 262144/32/4000 |
| semio-plugin | 89 % | 233423 B, 17 f, 3286 l | default 262144/32/4000 | 94 % | default 262144/32/4000 |
| semio-framework-replication-causal | 73 % | 192158 B, 14 f, 2690 l | default 262144/32/4000 | 94 % | default 262144/32/4000 |
| semio-framework-value-clone-source | 74 % | 193180 B, 9 f, 1061 l | default 262144/32/4000 | 94 % | default 262144/32/4000 |
| semio-os-vcs | 89 % | 232575 B, 27 f, 2738 l | default 262144/32/4000 | 94 % | default 262144/32/4000 |
| semio-plugin-decl-registry | 86 % | 192820 B, 12 f, 3430 l | default 262144/32/4000 | 93 % | default 262144/32/4000 |
| semio-os-store-replay-operation | 61 % | 160163 B, 6 f, 1232 l | default 262144/32/4000 | 93 % | default 262144/32/4000 |
| semio-plugin-reactor-patches | 36 % | 87223 B, 6 f, 1436 l | default 262144/32/4000 | 93 % | default 262144/32/4000 |
| semio-framework-value-intrinsic | 64 % | 155437 B, 12 f, 2566 l | default 262144/32/4000 | 92 % | default 262144/32/4000 |
| semio-plugin-tool-run | 73 % | 192443 B, 12 f, 2496 l | default 262144/32/4000 | 92 % | default 262144/32/4000 |
| semio-s-artifact-stdio-json-mutations-2 | 75 % | 137852 B, 24 f, 2287 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| semio-s-artifact-stdio-zip-schema | 78 % | 102446 B, 25 f, 2159 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-transitional | 66 % | 100922 B, 21 f, 1618 l | default 262144/32/4000 | 91 % | default 262144/32/4000 |
| semio-ui-runtime-reconcile | 48 % | 97583 B, 10 f, 1939 l | default 262144/32/4000 | 90 % | default 262144/32/4000 |
| semio-ui-declaration | 65 % | 121836 B, 14 f, 2605 l | default 262144/32/4000 | 90 % | default 262144/32/4000 |
| semio-framework-job | 48 % | 127078 B, 15 f, 1332 l | default 262144/32/4000 | 90 % | default 262144/32/4000 |
| semio-plugin-instance-app | 88 % | 230255 B, 12 f, 2920 l | default 262144/32/4000 | 90 % | default 262144/32/4000 |
| semio-os-store-engine-replay | 84 % | 221477 B, 9 f, 791 l | default 262144/32/4000 | 90 % | default 262144/32/4000 |
| semio-os-kernel-dsl-derive-expand | 64 % | 167592 B, 10 f, 2191 l | default 262144/32/4000 | 90 % | default 262144/32/4000 |
| semio-ui-declaration | 65 % | 121836 B, 14 f, 2605 l | default 262144/32/4000 | 90 % | default 262144/32/4000 |
| semio-framework-job | 48 % | 127078 B, 15 f, 1332 l | default 262144/32/4000 | 90 % | default 262144/32/4000 |
| semio-s-artifact-stdio-contract-editing | 67 % | 149853 B, 12 f, 2683 l | default 262144/32/4000 | 90 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-base-retained-insert | 89 % | 233749 B, 22 f, 3002 l | default 262144/32/4000 | 89 % | default 262144/32/4000 |
| semio-framework-number | 81 % | 106066 B, 10 f, 3226 l | default 262144/32/4000 | 89 % | default 262144/32/4000 |
| semio-ui-contract-builder | 73 % | 124992 B, 13 f, 2911 l | default 262144/32/4000 | 89 % | default 262144/32/4000 |
| semio-os-history | 57 % | 149795 B, 5 f, 1586 l | default 262144/32/4000 | 89 % | own row 270336/32/4000 |
| semio-s-artifact-stdio-semio-object-mut-family | 88 % | 36266 B, 28 f, 836 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-kit-mut-family | 88 % | 40145 B, 28 f, 858 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-text-mutations | 78 % | 53589 B, 25 f, 1020 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-framework-value-retirement | 85 % | 222123 B, 17 f, 2064 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xlsx-base-worksheet-source | 88 % | 231904 B, 19 f, 2720 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-mut-family | 88 % | 42414 B, 28 f, 1043 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-flow-mut-family | 88 % | 38442 B, 28 f, 962 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-document-mut-family | 88 % | 40992 B, 28 f, 999 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-model-mut-family | 84 % | 37156 B, 27 f, 835 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-presentation-mut-family | 78 % | 42713 B, 25 f, 967 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-mesh-mut-family | 88 % | 39769 B, 28 f, 859 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-plugin-command | 84 % | 220496 B, 10 f, 2480 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-text-mutations | 78 % | 53589 B, 25 f, 1020 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-framework-value-retirement | 85 % | 222123 B, 17 f, 2064 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xml-schema-2 | 69 % | 89115 B, 22 f, 1600 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-graph-mut-family | 84 % | 56146 B, 27 f, 1056 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-drawing-mut-family-2 | 81 % | 45018 B, 26 f, 958 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-mut-family-2 | 84 % | 41886 B, 27 f, 1015 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-cad-mut-family | 88 % | 41028 B, 28 f, 968 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-image-mut-family | 88 % | 37776 B, 28 f, 918 l | default 262144/32/4000 | 88 % | default 262144/32/4000 |
| semio-framework-tool-machine | 69 % | 180893 B, 9 f, 2630 l | default 262144/32/4000 | 87 % | default 262144/32/4000 |
| semio-os-history-record-decode | 87 % | 227420 B, 14 f, 1026 l | default 262144/32/4000 | 87 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-table-entropy | 60 % | 101226 B, 9 f, 2420 l | default 262144/32/4000 | 87 % | default 262144/32/4000 |
| semio-framework-io-control | 56 % | 147771 B, 8 f, 1026 l | default 262144/32/4000 | 87 % | default 262144/32/4000 |
| semio-os-dsl | 73 % | 175136 B, 17 f, 2905 l | default 262144/32/4000 | 87 % | default 262144/32/4000 |
| semio-framework-job-context-step | 80 % | 209296 B, 14 f, 1514 l | default 262144/32/4000 | 87 % | default 262144/32/4000 |
| semio-framework-replication-mutation | 67 % | 160648 B, 14 f, 2681 l | default 262144/32/4000 | 85 % | default 262144/32/4000 |
| semio-plugin-interaction | 54 % | 115272 B, 13 f, 2176 l | default 262144/32/4000 | 85 % | default 262144/32/4000 |
| semio-framework-kernel | 46 % | 93832 B, 8 f, 1852 l | default 262144/32/4000 | 85 % | default 262144/32/4000 |
| semio-os-store-engine-core | 85 % | 221895 B, 10 f, 3152 l | default 262144/32/4000 | 85 % | default 262144/32/4000 |
| semio-plugin-interaction | 54 % | 115272 B, 13 f, 2176 l | default 262144/32/4000 | 85 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-kit-mutations | 78 % | 59732 B, 25 f, 1136 l | default 262144/32/4000 | 84 % | default 262144/32/4000 |
| semio-s-artifact-stdio-xml-mutations | 62 % | 58398 B, 20 f, 1175 l | default 262144/32/4000 | 84 % | default 262144/32/4000 |
| semio-framework-io-sqlite-snapshot | 75 % | 195643 B, 13 f, 1390 l | default 262144/32/4000 | 84 % | default 262144/32/4000 |
| semio-plugin-extension | 70 % | 184427 B, 9 f, 2316 l | default 262144/32/4000 | 83 % | default 262144/32/4000 |
| semio-framework-trace | 57 % | 105749 B, 15 f, 2270 l | default 262144/32/4000 | 83 % | default 262144/32/4000 |
| semio-os-store-member-open | 72 % | 188571 B, 10 f, 2678 l | default 262144/32/4000 | 83 % | default 262144/32/4000 |
| semio-os-store-one-item-publication | 73 % | 196257 B, 11 f, 2324 l | own row 270336/32/4000 | 83 % | default 262144/32/4000 |
| semio-framework-actor | 60 % | 155984 B, 17 f, 2325 l | default 262144/32/4000 | 83 % | default 262144/32/4000 |
| semio-plugin-extension | 70 % | 184427 B, 9 f, 2316 l | default 262144/32/4000 | 83 % | default 262144/32/4000 |
| semio-framework-value-derive-expansion | 77 % | 202210 B, 7 f, 2925 l | default 262144/32/4000 | 83 % | default 262144/32/4000 |
| semio-framework-actor-vocabulary | 69 % | 135719 B, 13 f, 2758 l | default 262144/32/4000 | 82 % | default 262144/32/4000 |
| semio-os-services | 80 % | 176199 B, 15 f, 3200 l | default 262144/32/4000 | 82 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-animation-schema-3 | 78 % | 38401 B, 25 f, 910 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-graph-examples | 81 % | 144778 B, 22 f, 3244 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-s-artifact-stdio-zip-opc | 68 % | 155986 B, 17 f, 2728 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-s-artifact-stdio-txt-tests | 53 % | 139666 B, 14 f, 1982 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-document-mutations | 81 % | 83044 B, 26 f, 1581 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-video-mutations | 78 % | 49766 B, 25 f, 984 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-presentation-mutations | 34 % | 42174 B, 11 f, 684 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-mesh-io | 19 % | 27926 B, 6 f, 551 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-brep-viewer | 72 % | 71589 B, 23 f, 1283 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-plugin-instance-dispatch | 80 % | 208869 B, 13 f, 2189 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-s-artifact-stdio-zip-opc | 68 % | 155986 B, 17 f, 2728 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-s-artifact-stdio-txt-tests | 53 % | 139666 B, 14 f, 1982 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-document-mutations | 81 % | 83044 B, 26 f, 1581 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |
| semio-s-artifact-stdio-semio-mesh-mutations | 78 % | 74298 B, 25 f, 1265 l | default 262144/32/4000 | 81 % | default 262144/32/4000 |

11 measured crates have their own row.

## After the splits, 22:32 (by reading, not the repo counter)

A cargo pause was on, so no `repo` command ran. A small Python reader followed `mod` / `#[path]` / `include!` from each library root, test modules left out. Checked against the repo counter on seven unchanged crates: files and bytes agree (native-mutations had since changed); its line counts run 10 to 30 % low, so treat lines as approximate. Test builds were not counted. Lock files are not refreshed. The authoritative repeat with the repo counter on the component closure is still to do.

No energy crate is over 100 % in files or bytes.

| Crate | files | bytes | level (files or bytes) |
| --- | --- | --- | --- |
| em-editor-edit | 5 | 43,809 | 17 % |
| em-editor-window-model | 12 | 54,867 | 38 % |
| em-editor-window-model-gestures | 6 | 78,965 | 30 % |
| em-editor-window-results | 10 | 60,007 | 31 % |
| em-mut-window-layer / -gas | 21 / 21 | 31,667 / 28,069 | 66 % |
| em-mut-window-layer-optics | 25 | 38,738 | 78 % |
| em-mut-door / -properties | 13 / 25 | 18,007 / 34,102 | 41 % / 78 % |
| em-mut-model-weather | 9 | 11,280 | 28 % |

Still above 80 %: twelve mutation families at 29 or 30 of 32 files (one more leaf refuses them), em-native-mutations at 82 % by bytes.

Recount command: `browser-status.md`, "Handover", step 1.2.

## Repo counter on the mounted state, 2026-12-24 (authoritative)

992 crates (161 energy), approved per-crate rows applied, default features, run as `repo tools exec --light bun` in ten groups. **No crate is over its limit in the build.** Over only in their test builds: em-editor, em-native-mutations, em-mut-zone, em-mut-glazing, em-mut-construction, em-mut-solar-thermal, em-mut-thermostat. Full numbers: `.cache/energy-goal/crate-count/report.txt`. `🧭️selection` is left out, as before.
