# Energy browser acceptance

103 of 154 checks passed, 51 failed, 0 missing at http://127.0.0.1:55599/?plugin=energy.

| scenario | check | result | detail |
| --- | --- | --- | --- |
| boot | ready | pass | shell ready with a mounted surface |
| boot | model window | pass | window:["energy:s.energy.model@1/*#editor:1","energy.model.3d"], window:["energy:s.energy.model@1/*#editor:1","framework.window.table"] |
| boot | warm ready | pass |  |
| authoring | 600 loaded | pass |  |
| authoring | catalogue read | pass | 42 families |
| authoring | zones add row | pass |  |
| authoring | zones create | pass |  |
| authoring | zones undo create | pass |  |
| authoring | zones redo create | pass |  |
| authoring | zones selects | pass | Zone 64 · 50.00 m³Zone |
| authoring | zones has an editable field | pass | zone.name.input, zone.volume.input, zone.multiplier.input, zone.conditioned.toggle, zone.floor-area.toggle |
| authoring | zones edit | pass | zone.name.input: Zone 64 -> Acceptance entry |
| authoring | zones undo edit | FAIL | zone.name.input:  |
| authoring | zones delete row | FAIL |  |
| authoring | spaces add row | pass |  |
| authoring | spaces create | pass |  |
| authoring | spaces undo create | pass |  |
| authoring | spaces redo create | pass |  |
| authoring | spaces selects | pass | Space 64 · 20.00 m²Space |
| authoring | spaces has an editable field | pass | space.name.input, space.floor-area.input, space.zone.select |
| authoring | spaces edit | pass | space.name.input: Space 64 -> Acceptance entry |
| authoring | spaces undo edit | FAIL | space.name.input:  |
| authoring | spaces delete row | FAIL |  |
| authoring | surfaces add row | pass |  |
| authoring | surfaces create | pass |  |
| authoring | surfaces undo create | pass |  |
| authoring | surfaces redo create | pass |  |
| authoring | surfaces selects | pass | Surface 64 · exteriorWallSurface |
| authoring | surfaces has an editable field | pass | surface.name.input, surface.multiplier.input, surface.class.select, surface.boundary.select, surface.zone.select, surface.partner.select, surface.construction.select, surface.sun-exposed.toggle, surface.wind-exposed.toggle |
| authoring | surfaces edit | pass | surface.name.input: Surface 64 -> Acceptance entry |
| authoring | surfaces undo edit | FAIL | surface.name.input:  |
| authoring | surfaces delete row | FAIL |  |
| authoring | fenestrations add row | pass |  |
| authoring | fenestrations create | pass |  |
| authoring | fenestrations undo create | pass |  |
| authoring | fenestrations redo create | pass |  |
| authoring | fenestrations selects | pass | Window 64 · 2.00 m²Window |
| authoring | fenestrations has an editable field | pass | fenestration.name.input, fenestration.u-value.input, fenestration.area.input, fenestration.height.input, fenestration.sill-height.input, fenestration.frame.input, fenestration.divider.input, fenestration.overhang-depth.input, fenestration.overhang-offset.input, fenestration.fin-depth.input, fenestra |
| authoring | fenestrations edit | pass | fenestration.name.input: Window 64 -> Acceptance entry |
| authoring | fenestrations undo edit | FAIL | fenestration.name.input: Acceptance entry |
| authoring | fenestrations delete row | pass |  |
| authoring | fenestrations delete | pass |  |
| authoring | fenestrations undo delete | pass |  |
| authoring | shading_surfaces add row | pass |  |
| authoring | shading_surfaces create | pass |  |
| authoring | shading_surfaces undo create | pass |  |
| authoring | shading_surfaces redo create | pass |  |
| authoring | shading_surfaces selects | pass | ☔Shading surface 65 · 4 ptShading |
| authoring | shading_surfaces has an editable field | pass | shading.name.input, shading.transmittance.select |
| authoring | shading_surfaces edit | pass | shading.name.input: Shading surface 65 -> Acceptance entry |
| authoring | shading_surfaces undo edit | FAIL | shading.name.input: Acceptance entry |
| authoring | shading_surfaces delete row | FAIL |  |
| authoring | space_lists add row | pass |  |
| authoring | space_lists create | pass |  |
| authoring | space_lists undo create | pass |  |
| authoring | space_lists redo create | pass |  |
| authoring | space_lists selects | pass | Space list 65Space list · Not yet used by the simulation |
| authoring | space_lists has an editable field | pass | entity.name.input |
| authoring | space_lists edit | pass | entity.name.input: Space list 65 -> Acceptance entry |
| authoring | space_lists undo edit | FAIL | entity.name.input: Acceptance entry |
| authoring | space_lists delete row | FAIL |  |
| authoring | thermal_enclosures add row | pass |  |
| authoring | thermal_enclosures create | pass |  |
| authoring | thermal_enclosures undo create | pass |  |
| authoring | thermal_enclosures redo create | pass |  |
| authoring | thermal_enclosures selects | pass | Thermal enclosure 65Thermal enclosure · Not yet used by the simulation |
| authoring | thermal_enclosures has an editable field | pass | entity.name.input |
| authoring | thermal_enclosures edit | FAIL | entity.name.input: Acceptance entry -> Acceptance entry |
| authoring | thermal_enclosures undo edit | pass | entity.name.input: Acceptance entry |
| authoring | thermal_enclosures delete row | FAIL |  |
| authoring | adjacency_pairs add row | pass |  |
| authoring | adjacency_pairs create | pass |  |
| authoring | adjacency_pairs undo create | pass |  |
| authoring | adjacency_pairs redo create | pass |  |
| authoring | adjacency_pairs selects | pass | Surface adjacency 40 ↔ 41Surface adjacency · Not yet used by the simulation |
| authoring | adjacency_pairs has an editable field | pass |  |
| authoring | adjacency_pairs delete row | pass |  |
| authoring | adjacency_pairs delete | pass |  |
| authoring | adjacency_pairs undo delete | pass |  |
| authoring | materials add row | pass |  |
| authoring | materials create | pass |  |
| authoring | materials undo create | pass |  |
| authoring | materials redo create | pass |  |
| authoring | materials selects | pass | Material 65 · 0.10 m · 0.50 W/mKMaterial |
| authoring | materials has an editable field | pass | material.name.input, material.thickness.input, material.conductivity.input, material.density.input, material.specific-heat.input, material.roughness.select, material.thermal-absorptance.slider, material.solar-absorptance.slider, material.visible-absorptance.slider |
| authoring | materials edit | pass | material.name.input: Material 65 -> Acceptance entry |
| authoring | materials undo edit | FAIL | material.name.input: Acceptance entry |
| authoring | materials delete row | FAIL |  |
| authoring | glazing_materials add row | pass |  |
| authoring | glazing_materials create | pass |  |
| authoring | glazing_materials undo create | pass |  |
| authoring | glazing_materials redo create | pass |  |
| authoring | glazing_materials selects | pass | Glazing pane 65 · 0.00 mGlazing |
| authoring | glazing_materials has an editable field | pass | glazing.name.input, glazing.thickness.input, glazing.conductivity.input, glazing.solar-transmittance.slider, glazing.visible-transmittance.slider, glazing.emissivity-front.slider, glazing.emissivity-back.slider |
| authoring | glazing_materials edit | pass | glazing.name.input: Glazing pane 65 -> Acceptance entry |
| authoring | glazing_materials undo edit | FAIL | glazing.name.input: Acceptance entry |
| authoring | glazing_materials delete row | pass |  |
| authoring | glazing_materials delete | pass |  |
| authoring | glazing_materials undo delete | pass |  |
| authoring | gas_materials add row | pass |  |
| authoring | gas_materials create | pass |  |
| authoring | gas_materials undo create | pass |  |
| authoring | gas_materials redo create | pass |  |
| authoring | gas_materials selects | pass | Gas gap 66 · 0.01 m · AirGas gap |
| authoring | gas_materials has an editable field | pass | gas.name.input, gas.thickness.input, gas.kind.select |
| authoring | gas_materials edit | pass | gas.name.input: Gas gap 66 -> Acceptance entry |
| authoring | gas_materials undo edit | FAIL | gas.name.input: Acceptance entry |
| authoring | gas_materials delete row | pass |  |
| authoring | gas_materials delete | pass |  |
| authoring | gas_materials undo delete | pass |  |
| authoring | constructions add row | pass |  |
| authoring | constructions create | pass |  |
| authoring | constructions undo create | pass |  |
| authoring | constructions redo create | pass |  |
| authoring | constructions selects | pass | 🧱Construction 67 · 1 layersConstruction |
| authoring | constructions has an editable field | pass | construction.name.input, construction.add-layer.select, construction.layer.0.select |
| authoring | constructions edit | pass | construction.name.input: Construction 67 -> Acceptance entry |
| authoring | constructions undo edit | FAIL | construction.name.input: Acceptance entry |
| authoring | constructions delete row | FAIL |  |
| authoring | people add row | pass |  |
| authoring | people create | pass |  |
| authoring | people undo create | pass |  |
| authoring | people redo create | FAIL |  |
| authoring | people selects | FAIL | People load 67 · ZonePeople load · Only partly used by the simulation |
| authoring | lighting add row | FAIL |  |
| authoring | equipment add row | FAIL |  |
| authoring | infiltrations add row | FAIL |  |
| authoring | mechanical_ventilations add row | FAIL |  |
| authoring | daylight_zones add row | FAIL |  |
| authoring | room_air_models add row | FAIL |  |
| authoring | thermostats ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | humidistats ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | setpoint_managers ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | ideal_loads ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | zone_equipment ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | air_loops ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | outdoor_air_systems ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | plant_loops ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | electrical_load_centers ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | pv_systems ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | battery_storage ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | shw_systems ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | solar_thermal_systems ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | refrigeration_systems ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | water_systems ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | faults ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | sizing_objects ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | output_variables ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | constants ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | daily ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | weekly ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | annual ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| authoring | time_series ran | FAIL | TimeoutError: click: Timeout 30000ms exceeded. |
| console | no console errors | FAIL | 19 errors, first: [semio-plugin panic] panicked at semio-framework-value-shared-issuance-0.1.0/../../🦀️.rs:175:172: |

| measure | value |
| --- | --- |
| cold boot | 3890 ms |
| after boot page script heap | 45 MiB |
| after boot browser resident | 1120 MiB |
| after boot largest browser process | 849 MiB |
| warm boot | 3494 ms |
| create zones | 1217 ms |
| create spaces | 1529 ms |
| create surfaces | 1189 ms |
| create fenestrations | 1470 ms |
| create shading_surfaces | 1167 ms |
| create space_lists | 1226 ms |
| create thermal_enclosures | 1462 ms |
| create adjacency_pairs | 1459 ms |
| create materials | 1336 ms |
| create glazing_materials | 1454 ms |
| create gas_materials | 1426 ms |
| create constructions | 1457 ms |
| create people | 2155 ms |

## Console errors (19)

- [semio-plugin panic] panicked at semio-framework-value-shared-issuance-0.1.0/../../🦀️.rs:175:172:
- sealed source requires original granted handback
- PluginRuntime: worker fault of actor energy#1: shard 0 worker fault [handler/turn] {plugin.guest-panic} actor=energy#1 module=http://127.0.0.1:55599/%F0%9F%94%8C%EF%B8%8Fplugin-modules.52ba2e91aea7c6cf/%F0%9F%94%8B%EF%B8%8Fenergy/%F0%9F%8C%89%EF%B8%8Fbridge.js?v=1798197856104: plugin.guest-panic: sealed source requires original granted handback (reactor.poll handling job-completed at semio-framework-value-shared-issuance-0.1.0/../../🦀️.rs:175:172)
- PluginRuntime: worker fault of actor energy#1: plugin.guest-panic: sealed source requires original granted handback (reactor.poll handling job-completed at semio-framework-value-shared-issuance-0.1.0/../../🦀️.rs:175:172)
- PluginRuntime: guest of actor energy#1 is dead: plugin.guest-panic: sealed source requires original granted handback (reactor.poll handling job-completed at semio-framework-value-shared-issuance-0.1.0/../../🦀️.rs:175:172)
- PluginRuntime: plugin.actor-instance-lost — energy#1 died with shard null and must be re-created
- [semio-plugin panic] panicked at semio-framework-value-shared-issuance-0.1.0/../../🦀️.rs:175:172:
- sealed source requires original granted handback
- PluginRuntime: worker fault of actor energy#2: shard 1 worker fault [handler/turn] {plugin.guest-panic} actor=energy#2 module=http://127.0.0.1:55599/%F0%9F%94%8C%EF%B8%8Fplugin-modules.52ba2e91aea7c6cf/%F0%9F%94%8B%EF%B8%8Fenergy/%F0%9F%8C%89%EF%B8%8Fbridge.js?v=1798197856104: plugin.guest-panic: sealed source requires original granted handback (reactor.poll at semio-framework-value-shared-issuance-0.1.0/../../🦀️.rs:175:172)
- [os-shell] a folder read-back could not be restored 01a2acf1-b24c-7ff5-ba29-62f24b11d496 plugin.guest-panic: sealed source requires original granted handback (reactor.poll at semio-framework-value-shared-issuance-0.1.0/../../🦀️.rs:175:172)
- PluginRuntime: worker fault of actor energy#2: plugin.guest-panic: sealed source requires original granted handback (reactor.poll at semio-framework-value-shared-issuance-0.1.0/../../🦀️.rs:175:172)
- PluginRuntime: guest of actor energy#2 is dead: plugin.guest-panic: sealed source requires original granted handback (reactor.poll at semio-framework-value-shared-issuance-0.1.0/../../🦀️.rs:175:172)
- PluginRuntime: plugin.actor-instance-lost — energy#2 died with shard null and must be re-created
- [os-shell] a document port could not be retired Error: plugin actor energy#2 disposed
    at LFe (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30751:15663)
    at releaseInstanceMaps (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30788:63917)
    at Object.release (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30788:111666)
  
- [os-shell] tree window refresh failed Error: ShardClient actor disposed: energy#2
    at Sln.disposeActivation (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30742:48187)
    at Sln.dispose (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30742:46906)
    at uC.dispose (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30742:111882)

- [os-shell] tree window refresh failed Error: ShardClient actor disposed: energy#2
    at Sln.disposeActivation (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30742:48187)
    at Sln.dispose (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30742:46906)
    at uC.dispose (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30742:111882)

- [os-shell] tree window refresh failed Error: ShardClient actor disposed: energy#2
    at Sln.disposeActivation (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30742:48187)
    at Sln.dispose (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30742:46906)
    at uC.dispose (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30742:111882)

- [os-shell] tree window refresh failed Error: ShardClient actor disposed: energy#2
    at Sln.disposeActivation (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30742:48187)
    at Sln.dispose (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30742:46906)
    at uC.dispose (http://127.0.0.1:55599/%F0%9F%A7%B6%EF%B8%8Fbundles.a1901993c3002532/%F0%9F%9F%A6%EF%B8%8F-B5PRDGNe.js:30742:111882)

- PluginRuntime: worker fault of actor energy#2: shard 1 worker fault [handler/turn] {plugin.guest-panic} actor=energy#2 module=http://127.0.0.1:55599/%F0%9F%94%8C%EF%B8%8Fplugin-modules.52ba2e91aea7c6cf/%F0%9F%94%8B%EF%B8%8Fenergy/%F0%9F%8C%89%EF%B8%8Fbridge.js?v=1798197856104: plugin.guest-panic: sealed source requires original granted handback (reactor.poll at semio-framework-value-shared-issuance-0.1.0/../../🦀️.rs:175:172)
