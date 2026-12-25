# Energy browser acceptance

24 of 75 checks passed, 51 failed, 0 missing at http://127.0.0.1:52634/?plugin=energy.

| scenario | check | result | detail |
| --- | --- | --- | --- |
| boot | ready | pass | shell ready with a mounted surface |
| boot | model window | pass | window:["energy:s.energy.model@1/*#editor:1","energy.model.3d"], window:["energy:s.energy.model@1/*#editor:1","framework.window.table"] |
| boot | warm ready | pass |  |
| single-host | boots | pass |  |
| single-host | no request to another host | pass |  |
| single-host | no failing request | pass |  |
| single-host | an example is open | pass | tree rows |
| site | boots | pass |  |
| site | a service worker controls the page | pass |  |
| site | folders carry content hashes | pass | /🔌️plugin-modules.6508eb2abd89cb01/ /renderer-modules.669a7e8bb6c34cb8/ /🖼️assets.15d3034b20842352/ /🧶️bundles.c9289fe56aa4dc4d/ |
| site | the example is still there after a reload | FAIL |  |
| site | zone selected | pass | Zone · 129.60 m³ Zone |
| site | edit applies | FAIL |  |
| site | the edit survives a reload | FAIL |  |
| site | undo after a reload | pass |  |
| site | a broken file is said and offers to try again | pass |  |
| site | it starts after trying again | pass |  |
| edit | zone selected | FAIL | no tree row opened a zone form |
| exchange | export offered | pass | 1, 2, 3, 4, 5, 6, 7, 8, 1, 2, 3, 4, 5, 6, 7, 1, 2, 3, 4, 5, 6, 7, 8, 9, Set Terminology…, 1, 2, 3, 4, 5, 6, 7, 8, 9, Set drawing height…, Clear Selection, Select All, Set Selection Mode…, Set Granularity…, Load example…, Select weather artifact…, Clear weather artifact, Set surface property…, Set wi |
| exchange | open file offered | FAIL |  |
| exchange | export asks for the format | pass |  |
| exchange | export downloads a file | pass | BESTEST-600.json |
| exchange | export is not empty | pass | 13992 bytes |
| authoring | 600 loaded | pass |  |
| authoring | catalogue read | pass | 42 families |
| authoring | zones add row | FAIL |  |
| authoring | spaces add row | FAIL |  |
| authoring | surfaces add row | FAIL |  |
| authoring | fenestrations add row | FAIL |  |
| authoring | shading_surfaces add row | FAIL |  |
| authoring | space_lists add row | FAIL |  |
| authoring | thermal_enclosures add row | FAIL |  |
| authoring | adjacency_pairs add row | FAIL |  |
| authoring | materials add row | FAIL |  |
| authoring | glazing_materials add row | FAIL |  |
| authoring | gas_materials add row | FAIL |  |
| authoring | constructions add row | FAIL |  |
| authoring | people add row | FAIL |  |
| authoring | lighting add row | FAIL |  |
| authoring | equipment add row | FAIL |  |
| authoring | infiltrations add row | FAIL |  |
| authoring | mechanical_ventilations add row | FAIL |  |
| authoring | daylight_zones add row | FAIL |  |
| authoring | room_air_models add row | FAIL |  |
| authoring | thermostats add row | FAIL |  |
| authoring | humidistats add row | FAIL |  |
| authoring | setpoint_managers add row | FAIL |  |
| authoring | ideal_loads add row | FAIL |  |
| authoring | zone_equipment add row | FAIL |  |
| authoring | air_loops add row | FAIL |  |
| authoring | outdoor_air_systems add row | FAIL |  |
| authoring | plant_loops add row | FAIL |  |
| authoring | electrical_load_centers add row | FAIL |  |
| authoring | pv_systems add row | FAIL |  |
| authoring | battery_storage add row | FAIL |  |
| authoring | shw_systems add row | FAIL |  |
| authoring | solar_thermal_systems add row | FAIL |  |
| authoring | refrigeration_systems add row | FAIL |  |
| authoring | water_systems add row | FAIL |  |
| authoring | faults add row | FAIL |  |
| authoring | sizing_objects add row | FAIL |  |
| authoring | output_variables add row | FAIL |  |
| authoring | constants add row | FAIL |  |
| authoring | daily add row | FAIL |  |
| authoring | weekly add row | FAIL |  |
| authoring | annual add row | FAIL |  |
| authoring | time_series add row | FAIL |  |
| draw | 600 loaded | pass |  |
| draw | camera fits the drawing area | pass |  |
| draw | key z arms draw zone | pass | no cursor mark in the preview |
| draw | camera projection agrees with the working plane | FAIL | [10.8,-0.5,0] |
| draw | rectangle previews while dragging | pass | 14 marks |
| draw | drag draws a zone | FAIL |  |
| german | switch to German | FAIL |  |
| console | no console errors | FAIL | 1 errors, first: [site] loading broke off TypeError: network error |

| measure | value |
| --- | --- |
| cold boot | 3602 ms |
| after boot page script heap | 55 MiB |
| after boot browser resident | 1927 MiB |
| after boot largest browser process | 1601 MiB |
| warm boot | 3101 ms |

## Console errors (1)

- [site] loading broke off TypeError: network error
