const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔬️wgpu-renderer-renderer-io-retained/📦️native-hub-group.rs";
let source = await Bun.file(path).text();
const replace = (start, end, value) => {
  const first = source.indexOf(start), last = source.indexOf(end, first);
  if (first < 0 || last < 0) throw Error(`Missing Rust anchor: ${start}`);
  source = source.slice(0, first) + value + source.slice(last);
};
replace('    let selection: Value = match std::env::var("SEMIO_NATIVE_GROUP_SELECTION").as_deref() {', '    let _owner =', `    let plan: Value = serde_json::from_str(&std::env::var("SEMIO_NATIVE_GROUP_PLAN").expect("native group plan")).expect("native group plan JSON");
    let groups = plan.as_array().filter(|groups| !groups.is_empty() && groups.len() <= 32).expect("bounded native group plan");
    let mut tags = std::collections::BTreeSet::new();
    for group in groups {
        let tag = group["tag"].as_str().filter(|tag| !tag.is_empty()).expect("group tag");
        assert!(tags.insert(tag), "duplicate native group tag: {tag}");
        let members = group["members"].as_array().filter(|members| !members.is_empty() && members.len() <= 256).expect("bounded group members");
        let mut ids = std::collections::BTreeSet::new();
        for member in members {
            assert!(ids.insert(member.as_str().filter(|id| !id.is_empty()).expect("group member")), "duplicate group member");
        }
        if let Some(retain) = group.get("retain") {
            let retain_tag = retain["tag"].as_str().filter(|tag| !tag.is_empty()).expect("retained group tag");
            assert_ne!(tag, retain_tag, "sentinel tag must be unrelated");
            let retained = retain["members"].as_array().filter(|members| !members.is_empty() && members.len() <= 256).expect("bounded retained group members");
            let mut retained_ids = std::collections::BTreeSet::new();
            for member in retained {
                let id = member.as_str().filter(|id| !id.is_empty()).expect("retained group member");
                assert!(retained_ids.insert(id) && !ids.contains(id), "sentinel members must be unique and disjoint");
            }
        }
    }
`);
replace('        let (offer, roster) = shell.directory.native_hub_plugin_roster().expect("active Hub offer");', '        println!("native-hub-group-evidence {evidence}");', `        let initial = step(&shell, "initial", "succeeded", None);
        let mut group_evidence = Vec::new();
        for selection in groups {
            let tag = selection["tag"].as_str().expect("group tag");
            eprintln!("native-hub-group: starting {tag}");
            let (offer, roster) = shell.directory.native_hub_plugin_roster().expect("active Hub offer");
            let offer = offer.to_string();
            let ids: Vec<_> = roster.roster.packages.iter().filter(|package| package.tags.iter().any(|entry| entry == tag)).map(|package| package.plugin_id.clone()).collect();
            assert_eq!(json!(ids), selection["members"], "roster membership for {tag}");
            assert!(!ids.contains(&host_id), "Space must not be a target member");
            assert!(retained_members(&shell, &ids).is_empty(), "group must start dormant");
            let mut sentinel = BTreeMap::new();
            if let Some(retain) = selection.get("retain") {
                let retain_tag = retain["tag"].as_str().expect("retained group tag");
                let retain_ids: Vec<_> = roster.roster.packages.iter().filter(|package| package.tags.iter().any(|entry| entry == retain_tag)).map(|package| package.plugin_id.clone()).collect();
                assert_eq!(json!(retain_ids), retain["members"], "retained roster membership");
                assert!(!retain_ids.contains(&host_id));
                assert!(retained_members(&shell, &retain_ids).is_empty());
                let args = semio_renderer_wgpu_host_base::action_args_json!({ "tag": retain_tag, "nativeHubOffer": offer.clone() });
                action(&mut shell, "loadPluginGroup", args).await;
                pump_until(&mut shell, "retained group", |shell| shell.plugins.native_hub_group_load.is_none()).await;
                assert!(shell.plugins.plugin_install.is_none(), "retained group did not load");
                sentinel = retained_members(&shell, &retain_ids);
                assert_eq!(sentinel.len(), retain_ids.len());
                assert!(retained_members(&shell, &ids).is_empty(), "sentinel must leave target dormant");
            }
            let sentinel_ids: Vec<_> = sentinel.keys().cloned().collect();
            let mut observations = Vec::new();
            let mut previous = BTreeMap::new();
            let mut generation = None;
            for row in fixture["actions"].as_array().expect("group actions") {
                let name = row["action"].as_str().expect("action name");
                let verb = row["verb"].as_str().expect("framework verb");
                let expected = row["terminal"].as_str().expect("terminal outcome");
                let args = semio_renderer_wgpu_host_base::action_args_json!({ "tag": tag, "nativeHubOffer": offer.clone() });
                action(&mut shell, verb, args).await;
                let install = shell.plugins.plugin_install.as_ref().expect("group operation started");
                let operation = install.operation_id();
                assert!(install.is_running());
                if expected == "cancelled" {
                    let args = semio_renderer_wgpu_host_base::action_args_json!({ "operation": operation.to_string() });
                    action(&mut shell, CANCEL_PLUGIN_INSTALL_ACTION, args).await;
                }
                pump_until(&mut shell, name, |shell| shell.plugins.native_hub_group_load.is_none()).await;
                let terminal = match shell.plugins.plugin_install.as_ref().map(|install| &install.phase) {
                    None => "succeeded",
                    Some(ShellPluginInstallPhase::Cancelled) => "cancelled",
                    Some(phase) => panic!("{name} settled as {phase:?}"),
                };
                assert_eq!(terminal, expected, "{name}");
                let members = retained_members(&shell, &ids);
                if row["mounted"].as_bool().expect("mounted expectation") {
                    assert_eq!(members.len(), ids.len(), "{name}");
                    for (id, entry) in &members {
                        let retained = previous.get(id).is_some_and(|prior| entry.same_native_identity(prior));
                        assert_eq!(retained, expected == "cancelled", "{name}: {id}");
                    }
                    if expected == "succeeded" { generation = Some(operation); }
                } else {
                    assert!(members.is_empty(), "{name}");
                    generation = None;
                }
                let hosts: Vec<_> = shell.plugins.plugins.iter().filter(|entry| entry.plugin_id == host_id).collect();
                assert_eq!(hosts.len(), 1, "{name}: Space entry count");
                assert!(hosts[0].same_native_identity(&host_entry), "{name}: Space native identity");
                let retained = retained_members(&shell, &sentinel_ids);
                for (id, entry) in &sentinel {
                    assert!(retained.get(id).is_some_and(|current| current.same_native_identity(entry)), "{name}: retained native identity of {id}");
                }
                let mut observation = step(&shell, name, terminal, generation);
                observation["members"] = json!(members.keys().collect::<Vec<_>>());
                observation["retainedMembers"] = json!(retained.keys().collect::<Vec<_>>());
                for field in ["host", "session", "offer"] {
                    assert_eq!(observation[field], initial[field], "{name}: {field}");
                }
                observations.push(observation);
                previous = members;
            }
            if let Some(retain) = selection.get("retain") {
                let retain_tag = retain["tag"].as_str().expect("retained group tag");
                let args = semio_renderer_wgpu_host_base::action_args_json!({ "tag": retain_tag, "nativeHubOffer": offer });
                action(&mut shell, "unloadPluginGroup", args).await;
                pump_until(&mut shell, "unload retained group", |shell| shell.plugins.native_hub_group_load.is_none()).await;
                assert!(shell.plugins.plugin_install.is_none(), "retained group did not unload");
                assert!(retained_members(&shell, &sentinel_ids).is_empty(), "retained group must be unloaded");
                let after = step(&shell, "sentinel-unload", "succeeded", None);
                for field in ["host", "session", "offer"] { assert_eq!(after[field], initial[field]); }
                let hosts: Vec<_> = shell.plugins.plugins.iter().filter(|entry| entry.plugin_id == host_id).collect();
                assert_eq!(hosts.len(), 1);
                assert!(hosts[0].same_native_identity(&host_entry));
            }
            group_evidence.push(json!({ "tag": tag, "steps": observations }));
            eprintln!("native-hub-group: completed {tag}");
        }
        let evidence = json!({ "space": space, "host": initial["host"], "session": initial["session"], "offer": initial["offer"], "groups": group_evidence });
`);
if (Bun.argv.includes("--check")) {
  const { default: Parser } = await import(Bun.resolveSync("web-tree-sitter", process.cwd()));
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(Bun.resolveSync("tree-sitter-wasms/out/tree-sitter-rust.wasm", process.cwd())));
  const tree = parser.parse(source);
  if (!tree || tree.rootNode.hasError()) throw Error(`Rust syntax errors: ${tree?.rootNode.toString()}`);
  console.log("Staged native Rust parses successfully");
} else await Bun.write(path, source);
