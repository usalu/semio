use super::scoped_contribution_command;
use semio_framework::manifest::{CommandOwnerAddress, PackageDescriptor, TopicContribution};
use semio_framework_value::DslValue;
use std::{fs, path::Path};

#[derive(serde::Deserialize)]
struct ScopeFixture {
    receiver: String,
    app: String,
    cases: Vec<ScopeCase>,
    transport: Vec<TransportCase>,
}

#[derive(serde::Deserialize)]
struct ScopeCase {
    consumes: Vec<String>,
    providers: Vec<(String, String)>,
}

#[derive(serde::Deserialize)]
struct TransportCase {
    args: Vec<String>,
    indices: Option<std::collections::BTreeMap<String, u64>>,
}

#[test]
fn native_contribution_uses_declared_arguments() {
    let fixture: ScopeFixture = serde_json::from_str(include_str!("🧫️scope.json")).unwrap();
    let own = [TopicContribution::new("test.own", DslValue::Object(Default::default()))];
    for case in fixture.transport {
        let result = scoped_contribution_command(&fixture.receiver, &fixture.app, &[], None, case.args.iter().map(String::as_str), std::iter::once((fixture.receiver.as_str(), own.as_slice())));
        let Some(expected) = case.indices else {
            assert!(result.is_none());
            continue;
        };
        let (mut command, _) = result.unwrap();
        assert!(command.arguments.remove("json").is_some_and(|value| value.as_str().is_some_and(|text| !text.is_empty())));
        assert_eq!(command.arguments, expected.into_iter().map(|(key, value)| (key, DslValue::uint(value))).collect::<std::collections::BTreeMap<_, _>>());
    }
}

#[test]
fn native_scope_delivers_only_admitted_workpiece_contributions() {
    let fixture: ScopeFixture = serde_json::from_str(include_str!("🧫️scope.json")).unwrap();
    let path = "✏️s/🔌️plugins/🏭️process/🧩️extensions";
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|path| path.join("AGENTS.md").is_file() && path.join("✏️s").is_dir()).unwrap();
    for case in fixture.cases {
        let providers = case.providers.iter().map(|(folder, plugin_id)| {
            let descriptor: PackageDescriptor = serde_json::from_slice(&fs::read(workspace.join(path).join(folder).join("🧩️component/🔣️.json")).unwrap()).unwrap();
            assert_eq!(&descriptor.manifest.plugin_id, plugin_id);
            descriptor.manifest
        }).collect::<Vec<_>>();
        let borrowed = || providers.iter().map(|manifest| (manifest.plugin_id.as_str(), manifest.topic_contributions.as_slice()));
        let unrelated = [TopicContribution::new("flow.extension", DslValue::Object(Default::default()))];
        let (command, selected) = scoped_contribution_command(&fixture.receiver, &fixture.app, &case.consumes, None, ["json", "unit", "unitCount"].into_iter(), borrowed().chain([("foreign", unrelated.as_slice())])).unwrap();
        let expected = case.providers.iter().map(|(_, id)| id.clone()).collect::<Vec<_>>();
        assert_eq!(selected, expected);
        assert_eq!(command.address.command_id, "setContributions");
        assert!(matches!(command.address.owner, CommandOwnerAddress::App { ref plugin_id, ref app_id } if plugin_id == &fixture.receiver && app_id == &fixture.app));
        let json = command.arguments["json"].as_str().unwrap();
        let entries = semio_framework::parse_contributions(json);
        assert_eq!(entries.len(), expected.len());
        for (entry, provider) in entries.iter().zip(&providers) {
            assert_eq!(entry.plugin_id, provider.plugin_id);
            assert_eq!(entry.topic_contribution.as_ref(), provider.topic_contributions.first());
        }
        let (_, enabled) = scoped_contribution_command(&fixture.receiver, &fixture.app, &case.consumes, None, ["json", "unit", "unitCount"].into_iter(), borrowed().skip(1)).unwrap();
        assert_eq!(enabled, expected[1..]);
        assert!(scoped_contribution_command(&fixture.receiver, &fixture.app, &case.consumes, Some(&[]), ["json"].into_iter(), borrowed()).is_none());
    }
}

#[test]
fn native_actor_source_matches_portable_cases() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🎯️native-actor-source.json")).unwrap();
    for case in cases {
        let source = super::native_actor_source(case["broker"].as_bool().unwrap(), case["healthy"].as_bool().unwrap(), case["leased"].as_bool().unwrap(), case["active"].as_bool().unwrap(), case["matching"].as_bool().unwrap());
        let expected = match case["source"].as_str().unwrap() { "resident" => super::NativeActorSource::Resident, "accepted" => super::NativeActorSource::Accepted, "refuse" => super::NativeActorSource::Refuse, _ => panic!("unknown source") };
        assert_eq!(source, expected, "{}", case["name"]);
    }
}
