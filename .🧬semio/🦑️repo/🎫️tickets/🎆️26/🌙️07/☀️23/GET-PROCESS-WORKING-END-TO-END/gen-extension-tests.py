import pathlib, sys
root = pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🧩️extensions")
tests = "🧪️tests/🔬️unit/🦀️.rs"
template = r'''use super::*;

use semio_s_plugin_process_catalog_json_oracle as json_oracle;

fn recipe_parameters(recipe: &MeasureRecipe) -> Vec<&str> {
    match recipe {
        MeasureRecipe::DiscCut { diameter, kerf } => vec![diameter, kerf],
        MeasureRecipe::BladeCut { kerf, length, depth } => vec![kerf, length, depth],
        MeasureRecipe::PocketCut { diameter, depth } => vec![diameter, depth],
        MeasureRecipe::SlotCut { width, length, depth } => vec![width, length, depth],
        MeasureRecipe::SphereCut { radius } | MeasureRecipe::SphereAttach { radius } => vec![radius],
        MeasureRecipe::BoreDrill { radius, depth } => vec![radius, depth],
        MeasureRecipe::CylinderAttach { radius, length } => vec![radius, length],
        MeasureRecipe::BoxAttach { width, depth, height } => vec![width, depth, height],
    }
}

fn operand_parameter(operand: &RuleOperand) -> Option<&str> {
    match operand {
        RuleOperand::Parameter { id } => Some(id),
        _ => None,
    }
}

fn texts(machines: &[WorkshopMachine]) -> Vec<(String, &CatalogText)> {
    let mut all = Vec::new();
    for machine in machines {
        all.push((format!("{}.label", machine.id), &machine.label));
        all.push((format!("{}.description", machine.id), &machine.description));
        for capability in &machine.capabilities {
            let path = format!("{}.{}", machine.id, capability.id);
            all.push((format!("{path}.label"), &capability.label));
            all.push((format!("{path}.description"), &capability.description));
            all.extend(capability.parameters.iter().map(|parameter| (format!("{path}.{}", parameter.id), &parameter.label)));
            all.extend(capability.rules.iter().map(|rule| (format!("{path}.{}", rule.id), &rule.message)));
        }
    }
    all
}

fn has_duplicates(mut ids: Vec<&str>) -> bool {
    let length = ids.len();
    ids.sort_unstable();
    ids.dedup();
    ids.len() != length
}

#[semio_framework_async_macros::async_test]
async fn every_machine_capability_parameter_and_rule_id_is_unique() {
    let machines = {Type}.machines();
    assert!(!has_duplicates(machines.iter().map(|machine| machine.id.as_str()).collect()), "duplicate machine id");
    for machine in &machines {
        assert!(!has_duplicates(machine.capabilities.iter().map(|capability| capability.id.as_str()).collect()), "duplicate capability id on {}", machine.id);
        for capability in &machine.capabilities {
            assert!(!has_duplicates(capability.parameters.iter().map(|parameter| parameter.id.as_str()).collect()), "duplicate parameter on {}.{}", machine.id, capability.id);
            assert!(!has_duplicates(capability.rules.iter().map(|rule| rule.id.as_str()).collect()), "duplicate rule on {}.{}", machine.id, capability.id);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_recipe_and_rule_parameter_resolves() {
    for machine in {Type}.machines() {
        for capability in &machine.capabilities {
            let ids: Vec<&str> = capability.parameters.iter().map(|parameter| parameter.id.as_str()).collect();
            for name in recipe_parameters(&capability.recipe) {
                assert!(ids.contains(&name), "{}.{}: recipe references unknown parameter '{name}'", machine.id, capability.id);
            }
            for rule in &capability.rules {
                for name in [&rule.left, &rule.right].into_iter().filter_map(operand_parameter) {
                    assert!(ids.contains(&name), "{}.{}.{}: rule references unknown parameter '{name}'", machine.id, capability.id, rule.id);
                }
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_parameter_has_a_realistic_range_default_and_step_grid() {
    for machine in {Type}.machines() {
        for capability in &machine.capabilities {
            for parameter in &capability.parameters {
                let path = format!("{}.{}.{}", machine.id, capability.id, parameter.id);
                assert!([parameter.value, parameter.min, parameter.max, parameter.step].iter().all(|number| number.is_finite()), "{path}: non-finite number");
                assert!(parameter.min < parameter.max, "{path}: min must be below max");
                assert!(parameter.step > 0.0, "{path}: step must be positive");
                assert!(parameter.value >= parameter.min && parameter.value <= parameter.max, "{path}: default outside [min,max]");
                let steps = (parameter.value - parameter.min) / parameter.step;
                assert!((steps - steps.round()).abs() < 1e-6, "{path}: default is off the step grid");
                if parameter.unit == ParameterUnit::Length {
                    assert!(parameter.min >= 0.0 && parameter.max <= 20.0, "{path}: length outside plausible SI metres");
                }
                if parameter.unit == ParameterUnit::Angle {
                    assert!(parameter.max <= std::f64::consts::TAU, "{path}: angle must be in radians");
                }
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_text_is_bilingual() {
    for (path, text) in texts(&{Type}.machines()) {
        assert!(text.en.trim().len() >= 3 && text.de.trim().len() >= 3, "{path}: empty en/de text");
        assert_ne!(text.en, text.de, "{path}: en and de must differ");
    }
}

#[semio_framework_async_macros::async_test]
async fn catalog_is_exhaustive_with_multi_capability_machines() {
    let machines = {Type}.machines();
    assert!(machines.len() >= 10, "need at least 10 machines, got {}", machines.len());
    assert!(machines.iter().filter(|machine| machine.capabilities.len() >= 2).count() >= 2, "need several multi-capability machines");
    assert!(machines.iter().all(|machine| (1..=4).contains(&machine.capabilities.len())));
    assert!(machines.iter().all(|machine| !machine.icon_id.is_empty() && machine.capabilities.iter().all(|capability| !capability.icon_id.is_empty())));
}

#[semio_framework_async_macros::async_test]
async fn rules_are_well_formed_and_cover_warning_and_placement() {
    let machines = {Type}.machines();
    let rules: Vec<&CapabilityRule> = machines.iter().flat_map(|machine| &machine.capabilities).flat_map(|capability| &capability.rules).collect();
    assert!(rules.iter().any(|rule| rule.severity == RuleSeverity::Warning), "no warning rule");
    assert!(rules.iter().any(|rule| matches!(rule.left, RuleOperand::Placement { .. }) || matches!(rule.right, RuleOperand::Placement { .. })), "no placement rule");
    assert!(rules.iter().any(|rule| matches!(rule.left, RuleOperand::Parameter { .. }) && matches!(rule.right, RuleOperand::Parameter { .. })), "no parameter-to-parameter rule");
    assert!(rules.iter().all(|rule| rule.factor.is_finite() && rule.factor > 0.0 && rule.margin.is_finite()));
    for machine in &machines {
        for capability in &machine.capabilities {
            assert!(capability.rules.iter().any(|rule| rule.severity == RuleSeverity::Error), "{}.{} has no blocking rule", machine.id, capability.id);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_capability_has_a_realistic_duration() {
    for machine in {Type}.machines() {
        for capability in &machine.capabilities {
            let duration = &capability.duration;
            assert!(duration.setup_seconds > 0.0 && duration.setup_seconds <= 3600.0, "{}.{}: setup", machine.id, capability.id);
            assert!(duration.seconds_per_cubic_meter > 0.0 && duration.seconds_per_cubic_meter.is_finite(), "{}.{}: rate", machine.id, capability.id);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn machines_round_trip_json() {
    let machines = {Type}.machines();
    let json = semio_framework_pack_json::to_json_string(&machines);
    let parsed: Vec<WorkshopMachine> = semio_framework_pack_json::from_json_str(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("deserialize");
    assert_eq!(parsed, machines);
    json_oracle::verify({Type}.catalog_id(), &json);
}

#[semio_framework_async_macros::async_test]
async fn catalog_has_{id}_identity() {
    let catalog = {Type};
    assert_eq!(catalog.catalog_id(), "{id}");
    assert_eq!(catalog.label().en, "{en}");
    assert_eq!(catalog.label().de, "{de}");
}

#[semio_framework_async_macros::async_test]
async fn bundle_contributes_{id}_machines_for_process3d_play() {
    let mut original_caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original extension fixture caller");
    let mut cx = original_caller.context();
    let manifest = bundle().into_manifest_cold(&mut cx).unwrap();
    assert_eq!(manifest.extension_id, "process-extension-{id}");
    assert_eq!(manifest.extends, "process");
    assert_eq!(manifest.topic_contributions.len(), 1);
    let topic_contribution = &manifest.topic_contributions[0];
    assert_eq!(topic_contribution.topic, "process.machines");
    let payload = &topic_contribution.payload;
    assert_eq!(payload["appId"].as_str(), Some("process3d-play"));
    assert_eq!(payload["moduleId"].as_str(), Some("{id}"));
    assert_eq!(payload["label"]["en"].as_str(), Some("{en}"));
    assert_eq!(payload["label"]["de"].as_str(), Some("{de}"));
    assert!(semio_framework_pack_json::from_json_str::<Vec<WorkshopMachine>>(payload["machinesJson"].as_str().expect("string"), semio_framework_pack_json::JsonMemberPolicy::Reject).is_ok());

    let fuel = cx.fuel_remaining();
    drop(cx);
    original_caller.retire(fuel).expect("original extension fixture source close");
}
'''
for folder, cid, typ, en, de in [("🔩️metal","metal","MetalCatalog","Metal","Metall"),("🪵️wood","wood","WoodCatalog","Wood","Holz"),("🧱️concrete","concrete","ConcreteCatalog","Concrete","Beton"),("🤖️robotic","robotic","RoboticCatalog","Robotic","Robotik")]:
    body = template.replace("{Type}", typ).replace("{id}", cid).replace("{en}", en).replace("{de}", de)
    (root / folder / tests).write_text(body)
