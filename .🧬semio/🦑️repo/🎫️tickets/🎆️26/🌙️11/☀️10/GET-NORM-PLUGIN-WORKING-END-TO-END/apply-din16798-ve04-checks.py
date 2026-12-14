from pathlib import Path
import os,sys,tarfile,io

ticket=Path(__file__).parent
s=next(Path("✏️s/🔌️plugins/📕️norm").glob("🗿️artifacts/*din16798/**/✳️any"))
c=s/"🧬️schema/💡️inferences/⚖️checks"

def change(content, old, new):
    assert content.count(old)==1, old[:150]
    return content.replace(old,new)

def shared(text):
    return change(text, "    #[test]\n    fn calculation_of_outdoor_air_at_diffusers_matches_neutral_vectors()", """    /// 🧾️ Returns documented effectiveness and diffuser airflow when the project supplies an applicable basis.\n    pub(crate) fn recorded_project_outdoor_air(
        document: &semio_s_artifact_norm_din16798_model::Din16798Snapshot,
        zone: &ZoneDocument,
        breathing_zone_m3_h: impl FnOnce() -> Option<f64>,
    ) -> Result<Option<(f64, f64)>, ()> {
        let factor = match (zone.ventilation_effectiveness, zone.ventilation_effectiveness_reference.as_deref()) {
            (None, None) => return Ok(None),
            (Some(factor), Some(reference)) if !reference.trim().is_empty() => factor,
            _ => return Err(()),
        };
        let mut linked = document.vent_systems.iter().filter(|system| system.id == zone.vent_system_id);
        let valid_system = linked.next().is_some_and(|system| matches!(system.system_type.trim(), "central_mech" | "decentral_mech"))
            && linked.next().is_none();
        let non_residential = matches!(zone.usage_type.trim().to_ascii_lowercase().as_str(), "office" | "classroom" | "retail" | "meeting" | "kitchen" | "corridor");
        if !valid_system || !non_residential {
            return Err(());
        }
        let required = breathing_zone_m3_h().and_then(|flow| project_outdoor_air_at_diffusers_m3_h(flow, factor));
        required.map(|flow| Some((factor, flow))).ok_or(())
    }

    #[test]
    fn calculation_of_outdoor_air_at_diffusers_matches_neutral_vectors()""")

def room(text):
    text=change(text, """    let q_method = q_design.unwrap_or(0.0);
    let q_hygiene = hygienic_outdoor_air_minimum_m3_h(zone.occupants, usage);
    let q_req = q_method.max(q_hygiene);""","""    let project_airflow = part_3::recorded_project_outdoor_air(doc, zone, || q_design.ok());
    let q_method = match project_airflow {
        Ok(Some((_, required))) => required,
        Ok(None) => q_design.unwrap_or(0.0),
        Err(()) => 0.0,
    };
    let q_hygiene = hygienic_outdoor_air_minimum_m3_h(zone.occupants, usage);
    let q_req = q_method.max(q_hygiene);""")
    text=change(text, """    if q_hygiene > 0.0 && q_design.is_ok() {""","""    if q_hygiene > 0.0 && q_design.is_ok() && project_airflow.is_ok() {""")
    text=change(text, """    let mut bv = CheckResult::assess(
        format!("din16798-1.vent.{}", zone.id), "DIN EN 16798-1", ClauseId::new("EN 16798-1", governing_clause, "q"),""","""    let (standard_part, clause) = match project_airflow {
        Ok(Some((factor, required))) => {
            explanation_en.push_str(&format!(" Documented ventilation effectiveness {factor:.3} gives {required:.1} m³/h outdoor air at the diffusers under DIN EN 16798-3:2017 §10.1.2."));
            explanation_de.push_str(&format!(" Die nachgewiesene Lüftungseffektivität {factor:.3} ergibt nach DIN EN 16798-3:2017 §10.1.2 am Luftdurchlass {required:.1} m³/h Außenluft."));
            if required >= q_hygiene {
                ("DIN EN 16798-3", ClauseId::new("EN 16798-3", "10.1.2", "q_V,ODA"))
            } else {
                ("DIN EN 16798-1", ClauseId::new("EN 16798-1", governing_clause, "q"))
            }
        }
        Err(()) => {
            explanation_en.push_str(" The project ventilation-effectiveness correction needs a positive factor, its evidence reference, an applicable non-residential mechanical system and a verified breathing-zone target.");
            explanation_de.push_str(" Für die projektspezifische Korrektur sind ein positiver Faktor, der zugehörige Nachweis, eine geeignete mechanische Anlage im Nichtwohngebäude und ein nachgewiesener Volumenstrom im Atembereich erforderlich.");
            ("DIN EN 16798-1", ClauseId::new("EN 16798-1", governing_clause, "q"))
        }
        Ok(None) => ("DIN EN 16798-1", ClauseId::new("EN 16798-1", governing_clause, "q")),
    };
    let mut bv = CheckResult::assess(
        format!("din16798-1.vent.{}", zone.id), standard_part, clause,""")
    return change(text, """    if q_design.is_err() && q >= q_req {""","""    if (q_design.is_err() || project_airflow.is_err()) && q >= q_req {""")

def system(text):
    text=change(text, """    let q_capacity_required: f64 = served.iter().map(|z| {
        z.outdoor_air_supplied_m3_h.max(part_1::hygienic_outdoor_air_minimum_m3_h(z.occupants, parse_usage(&z.usage_type)))
    }).sum();""","""    let mut unresolved_effectiveness = false;
    let mut corrected_zones = 0;
    let q_capacity_required: f64 = served.iter().map(|zone| {
        let usage = parse_usage(&zone.usage_type);
        let minimum = part_1::hygienic_outdoor_air_minimum_m3_h(zone.occupants, usage);
        let assigned = zone.outdoor_air_supplied_m3_h.max(minimum);
        match recorded_project_outdoor_air(doc, zone, || {
            let category = parse_category(&zone.comfort_category);
            part_1::required_outdoor_air_for_method(
                doc.annex, VentMethod::parse(&zone.vent_method), zone.occupants, zone.floor_area_m2,
                category, usage, parse_pollution(&zone.pollution_class), part_1::co2_above_outdoor_ppm(doc.annex, category),
            ).ok()
        }) {
            Ok(Some((_, required))) => {
                corrected_zones += 1;
                assigned.max(required)
            }
            Ok(None) => assigned,
            Err(()) => {
                unresolved_effectiveness = true;
                assigned
            }
        }
    }).sum();""")
    text=change(text, """        } else {
            bc = bc.utilization(Quantity::new(QuantityKind::VentilationRate, q_capacity_required), Quantity::new(QuantityKind::VentilationRate, q_design.max(1e-9)))
                .explanation(loc(
                    format!("Assigned outdoor air {q_served:.1} m³/h across {} zones. Capacity needed {q_capacity_required:.1} m³/h after applying each zone's hygienic minimum. Design capacity {q_design:.1} m³/h.", served.len()),
                    format!("Zugeordnete Außenluft {q_served:.1} m³/h für {} Zonen. Erforderliche Kapazität {q_capacity_required:.1} m³/h nach Berücksichtigung des hygienischen Mindestwerts jeder Zone. Auslegungskapazität {q_design:.1} m³/h.", served.len()),
                ));
            if q_capacity_required > q_design {""","""        } else {
            let (mut en, mut de) = if corrected_zones == 0 && !unresolved_effectiveness {
                (
                    format!("Assigned outdoor air {q_served:.1} m³/h across {} zones. Capacity needed {q_capacity_required:.1} m³/h after applying each zone's hygienic minimum. Design capacity {q_design:.1} m³/h.", served.len()),
                    format!("Zugeordnete Außenluft {q_served:.1} m³/h für {} Zonen. Erforderliche Kapazität {q_capacity_required:.1} m³/h nach Berücksichtigung des hygienischen Mindestwerts jeder Zone. Auslegungskapazität {q_design:.1} m³/h.", served.len()),
                )
            } else {
                (
                    format!("Assigned outdoor air {q_served:.1} m³/h across {} zones. Required documented capacity {q_capacity_required:.1} m³/h. Design capacity {q_design:.1} m³/h.", served.len()),
                    format!("Zugeordnete Außenluft {q_served:.1} m³/h für {} Zonen. Dokumentierter Kapazitätsbedarf {q_capacity_required:.1} m³/h. Auslegungskapazität {q_design:.1} m³/h.", served.len()),
                )
            };
            if corrected_zones > 0 {
                en.push_str(" Includes the evidenced diffuser outdoor-air targets and the hygienic minimum per zone.");
                de.push_str(" Berücksichtigt die nachgewiesenen Außenluft-Sollwerte am Luftdurchlass und den hygienischen Mindestwert je Zone.");
            }
            if unresolved_effectiveness {
                en.push_str(" Resolve the outstanding ventilation-effectiveness evidence in the linked zones.");
                de.push_str(" Die offenen Nachweise zur Lüftungseffektivität der verknüpften Zonen klären.");
            }
            bc = bc.utilization(Quantity::new(QuantityKind::VentilationRate, q_capacity_required), Quantity::new(QuantityKind::VentilationRate, q_design.max(1e-9)))
                .explanation(loc(en, de));
            if unresolved_effectiveness && q_capacity_required <= q_design {
                bc = bc.status(CheckStatus::UnverifiedBasis);
            }
            if q_capacity_required > q_design {""")
    return text

def test(text):
    return change(text, "#[test]\nfn slovenian_monthly_fan_evidence_reaches_the_normal_report()", """#[test]
fn recorded_effectiveness_changes_both_outdoor_air_verdicts() {
    use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
    let mut document = Din16798Snapshot::compliant_office();
    document.annex = AnnexChoice::En;
    document.zones.truncate(1);
    document.vent_systems.truncate(1);
    let system_id = document.vent_systems[0].id.clone();
    document.vent_systems[0].system_type = "central_mech".into();
    let zone = &mut document.zones[0];
    zone.vent_system_id = system_id.clone();
    zone.usage_type = "office".into();
    zone.vent_method = "method_2_limit_concentration".into();
    zone.comfort_category = "II".into();
    zone.occupants = 4;
    let zone_id = format!("din16798-1.vent.{}", zone.id);
    let capacity_id = format!("din16798-3.capacity.{system_id}");
    let baseline = check_full_environment(&document);
    let unadjusted = baseline.checks.iter().find(|row| row.id == zone_id).unwrap().limit.value;
    let hygienic = part_1::hygienic_outdoor_air_minimum_m3_h(4, OccupancyType::Office);
    assert!(unadjusted > hygienic);
    document.zones[0].outdoor_air_supplied_m3_h = unadjusted;
    document.vent_systems[0].design_airflow_m3_h = unadjusted;
    document.zones[0].ventilation_effectiveness = Some(0.5);
    document.zones[0].ventilation_effectiveness_reference = Some("Commissioning measurement VE-1".into());
    let report = check_full_environment(&document);
    let room = report.checks.iter().find(|row| row.id == zone_id).unwrap();
    let capacity = report.checks.iter().find(|row| row.id == capacity_id).unwrap();
    assert_eq!(room.limit.value, unadjusted * 2.0);
    assert_eq!(capacity.computed.value, room.limit.value);
    assert_eq!((room.status, capacity.status), (CheckStatus::Fail, CheckStatus::Fail));

    document.zones[0].ventilation_effectiveness = Some(4.0);
    let report = check_full_environment(&document);
    let room = report.checks.iter().find(|row| row.id == zone_id).unwrap();
    assert_eq!(room.limit.value, hygienic);
    assert_eq!(room.status, CheckStatus::Pass);

    document.zones[0].ventilation_effectiveness_reference = Some(" ".into());
    let report = check_full_environment(&document);
    for id in [&zone_id, &capacity_id] {
        assert_eq!(report.checks.iter().find(|row| &row.id == id).unwrap().status, CheckStatus::UnverifiedBasis);
    }
    document.zones[0].ventilation_effectiveness_reference = Some("Commissioning measurement VE-1".into());
    document.vent_systems[0].system_type = "natural".into();
    let report = check_full_environment(&document);
    for id in [&zone_id, &capacity_id] {
        assert_eq!(report.checks.iter().find(|row| &row.id == id).unwrap().status, CheckStatus::UnverifiedBasis);
    }
}

#[test]
fn slovenian_monthly_fan_evidence_reaches_the_normal_report()""")

editors = {
    c/"📜️annex-parameters-and-parts/🦀️.rs": shared,
    c/"🏠️zone-evaluation/🦀️.rs": room,
    c/"🌀️vent-and-envelope-evaluation/🦀️.rs": system,
    c/"🧪️tests/🔬️comfort-vectors/🦀️.rs": test,
}
before = {p:p.read_bytes() for p in editors}
after = {p:fn(before[p].decode()).encode() for p,fn in editors.items()}
if "--apply" not in sys.argv:
    print("Validated DIN EN 16798 VE-04 check transformation against live preimages")
    sys.exit(0)
model=(s/"🧬️schema/📸️snapshot/🦀️.rs").read_text()
assert "pub ventilation_effectiveness: Option<f64>" in model
assert "pub ventilation_effectiveness_reference: Option<String>" in model
gd=ticket/"🗑️generated"
with tarfile.open(gd/"din16798-ve04-check-preimages.tgz","x:gz") as archive:
    for i,(p,data) in enumerate(before.items()):
        member=tarfile.TarInfo(f"{i}/{p.name}"); member.size=len(data)
        archive.addfile(member,io.BytesIO(data))
for i,(p,data) in enumerate(after.items()):
    tmp=gd/f"ve04-check-{i}.pending"
    with tmp.open("xb") as f: f.write(data)
    tmp.chmod(p.stat().st_mode & 0o777)
assert all(p.read_bytes()==data for p,data in before.items())
for i,p in enumerate(after):
    assert p.read_bytes()==before[p]
    os.replace(gd/f"ve04-check-{i}.pending",p)
assert all(p.read_bytes()==data for p,data in after.items())
print("Applied the shared VE-04 report and linked system correction")
