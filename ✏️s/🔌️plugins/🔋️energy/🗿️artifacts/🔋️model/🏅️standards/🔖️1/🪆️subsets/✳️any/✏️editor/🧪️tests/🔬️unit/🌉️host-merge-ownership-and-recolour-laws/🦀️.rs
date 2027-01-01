/// 🌉️ Host merge round trip, app level ownership and the finalized-run recolour laws.

//#region 🌉️HostMergeRoundTrip
/// 🌉️ Exactly what the react host dispatches for a `Trigger::Change` control: the descriptor's own
/// authored args with the control's value merged in under the literal key `value`
/// (`🗣️Interpreter/🟦️.tsx` `dispatchDeclarativeControlAction`).
fn host_merged(authored: &[(&str, &str)], value: &str) -> semio_framework_value::DslValue {
    let mut entries: Vec<(String, semio_framework_value::DslValue)> = authored.iter().map(|(key, value)| ((*key).to_string(), semio_framework_value::DslValue::String((*value).to_string()))).collect();
    entries.retain(|(key, _)| key != "value");
    entries.push(("value".to_string(), semio_framework_value::DslValue::String(value.to_string())));
    semio_framework_value::DslValue::Object(entries)
}

/// 📍️ THE blocker the review found: the host merges the typed number under `value` and the bridge has to route it into
/// the slot `field` NAMES — and only that slot: a press sets one site field (`change-site-<field>`), so scalars a render
/// authored (possibly stale) never ride along. Before the `{field, value}` indirection the bridge read `northAxisDeg` by
/// name, found the key missing and silently wrote 0.0 — so this law round-trips the real wire payload.
#[semio_framework_async_macros::async_test]
async fn a_site_control_writes_the_number_the_host_merged_not_the_bridges_default() {
    let mut model = inspector_model();
    model.site.north_axis_deg = 15.0;
    model.site.latitude_deg = 47.5;
    model.site.longitude_deg = 8.5;
    model.site.elevation_m = 400.0;
    model.site.time_zone_hours = 1.0;
    let snapshot = snapshot_of(&model);

    let authored: Vec<(&str, String)> = vec![
        ("elevationM", model.site.elevation_m.to_string()),
        ("field", "northAxisDeg".to_string()),
        ("latitudeDeg", model.site.latitude_deg.to_string()),
        ("longitudeDeg", model.site.longitude_deg.to_string()),
        ("northAxisDeg", model.site.north_axis_deg.to_string()),
        ("timeZoneHours", model.site.time_zone_hours.to_string()),
    ];
    let borrowed: Vec<(&str, &str)> = authored.iter().map(|(key, value)| (*key, value.as_str())).collect();
    let args = host_merged(&borrowed, "30");
    let command = <EnergyModelEditor as ArtifactEditor>::command_from_action(SET_SITE_ACTION_ID, &mut Some((args).clone()), &mut None).expect("the site payload resolves");
    assert_eq!(command, EnergyModelEditorCommand::SetSite { latitude_deg: None, longitude_deg: None, elevation_m: None, time_zone_hours: None, north_axis_deg: Some(30.0) });

    let edited = applied(&snapshot, &command);
    assert!((edited.site.north_axis_deg - 30.0).abs() < 1e-12, "the site kept the typed north axis, not 0.0: {:?}", edited.site);
    assert!((edited.site.latitude_deg - 47.5).abs() < 1e-12, "the untouched scalars survive the edit: {:?}", edited.site);
    assert_eq!(emitted_kinds(&snapshot, &command), vec!["change-site-north-axis".to_string()]);
}

/// 🌡️ The same law for the thermostat's five-slot payload — a throttle-range edit used to write the
/// bridge's hard-coded 2.0 K whatever the user typed.
#[semio_framework_async_macros::async_test]
async fn a_thermostat_control_writes_the_number_the_host_merged_not_the_bridges_default() {
    let model = inspector_model();
    let thermostat = model.thermostats.first().expect("the demo has a thermostat").clone();
    let snapshot = snapshot_of(&model);
    let authored: Vec<(&str, String)> = vec![
        ("coolingSchedule", thermostat.cooling_setpoint_schedule_id.0.to_string()),
        ("coolingThrottleRangeK", thermostat.cooling_throttle_range_k.to_string()),
        ("field", "heatingThrottleRangeK".to_string()),
        ("heatingSchedule", thermostat.heating_setpoint_schedule_id.0.to_string()),
        ("heatingThrottleRangeK", thermostat.heating_throttle_range_k.to_string()),
        ("thermostat", thermostat.id.0.to_string()),
        ("zone", thermostat.zone_id.0.to_string()),
    ];
    let borrowed: Vec<(&str, &str)> = authored.iter().map(|(key, value)| (*key, value.as_str())).collect();
    let command = <EnergyModelEditor as ArtifactEditor>::command_from_action(SET_THERMOSTAT_SETPOINTS_ACTION_ID, &mut Some((host_merged(&borrowed, "4.5")).clone()), &mut None).expect("the thermostat payload resolves");
    assert_eq!(
        command,
        EnergyModelEditorCommand::SetThermostatSetpoints {
            thermostat: thermostat.id.0,
            zone: thermostat.zone_id.0,
            heating_schedule: thermostat.heating_setpoint_schedule_id.0,
            cooling_schedule: thermostat.cooling_setpoint_schedule_id.0,
            heating_throttle_range_k: 4.5,
            cooling_throttle_range_k: thermostat.cooling_throttle_range_k,
        }
    );
    let edited = applied(&snapshot, &command);
    assert!((edited.thermostats[0].heating_throttle_range_k - 4.5).abs() < 1e-12, "the thermostat kept the typed range, not 2.0");
    assert_eq!(edited.thermostats[0].cooling_setpoint_schedule_id, thermostat.cooling_setpoint_schedule_id, "the untouched schedule survives");

    let other = model.schedules.constants.iter().map(|schedule| schedule.id).find(|id| *id != thermostat.heating_setpoint_schedule_id).expect("a second constant schedule");
    let mut swapped = borrowed.clone();
    swapped[2] = ("field", "heatingSchedule");
    let command = <EnergyModelEditor as ArtifactEditor>::command_from_action(SET_THERMOSTAT_SETPOINTS_ACTION_ID, &mut Some((host_merged(&swapped, &other.0.to_string())).clone()), &mut None).expect("the schedule payload resolves");
    assert_eq!(applied(&snapshot, &command).thermostats[0].heating_setpoint_schedule_id, other);
}

/// 🚧️ The other review finding: `interzone` needs a partner, so the inspector picks the PARTNER and
/// the boundary follows. The round trip is the same host merge as above.
#[semio_framework_async_macros::async_test]
async fn picking_an_interzone_partner_makes_the_surface_interzone() {
    let model = inspector_model();
    let snapshot = snapshot_of(&model);
    let (first, second) = (model.surfaces[0].id, model.surfaces[1].id);
    let args = host_merged(&[("field", "interzonePartner"), ("id", &first.0.to_string())], &second.0.to_string());
    let command = <EnergyModelEditor as ArtifactEditor>::command_from_action(SET_SURFACE_PROPERTY_ACTION_ID, &mut Some((args).clone()), &mut None).expect("the partner payload resolves");
    assert_eq!(command, EnergyModelEditorCommand::SetSurfaceProperty { surface: first.0, property: "interzonePartner".into(), value: second.0.to_string(), partner_surface: 0 });
    assert_eq!(emitted_kinds(&snapshot, &command), vec!["change-surface-boundary-condition".to_string()]);
    assert_eq!(applied(&snapshot, &command).surfaces[0].outside_boundary_condition, OutsideBoundary::Interzone(second));

    assert_eq!(refusal(&snapshot, &surface_property(first.0, "interzonePartner", &first.0.to_string())), "app.command.invalid-payload", "a surface is never its own neighbour");
    assert_eq!(refusal(&snapshot, &surface_property(first.0, "interzonePartner", "9999")), "mutation.target-missing");
    assert_eq!(refusal(&snapshot, &surface_property(first.0, "interzonePartner", "0")), "app.command.invalid-payload");

    let interzone = applied(&snapshot, &command);
    let held = snapshot_of(&interzone);
    assert_eq!(applied(&held, &surface_property(first.0, "boundary", "interzone")).surfaces[0].outside_boundary_condition, OutsideBoundary::Interzone(second));
}
//#endregion 🌉️HostMergeRoundTrip




