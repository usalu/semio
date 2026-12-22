//! 🎮️ Rust side of the dashboard registry case: the subject half discovers the frozen fixture workspace with the real inventory crate and drives the real registry crate in process (listing, resolution, parameters, checks and refusals) instead of spawning an installed binary.
//! The subject half is gated behind the `sut` feature so the oracle role never compiles the implementation under test.
//! The command line only layer (`--param` words without a value, `--env` words without `=`, the status and silent stdout of a refused run) has no in-process seam and stays covered by the dashboard crate's own unit tests.
//!
//! @see ./🥒️.feature
//! @see ../../🎮️registry/🦀️.rs
//! @see ../../📚️inventory/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_repo_dashboard_inventory::{discover_with_catalog, fold_projects, registry, start_projected, Update};
    use semio_framework_repo_dashboard_registry::{Locale, Registry, Request, RunPolicy};
    use semio_repo_test_host::{parse_json, Context, Json, Outcome};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicBool;

    const WORKSPACE: &str = "shared://🎮️registry/🏗️workspace.json";
    const LAUNCHES: &str = "shared://🎮️registry/🎯️launches.json";
    const AXES: &str = "shared://🎮️registry/🎯️axes.json";
    const ALIASES: &str = "shared://🎮️registry/project-aliases.json";
    const PUBLICATION: &str = "shared://🎮️registry/catalogue-publication.json";
    const PLAYGROUND_ENV: [&str; 11] = ["SEMIO_APP_ID", "VITE_SEMIO_APP_ID", "S_OS_PORT", "SEMIO_PLUGIN", "SEMIO_RENDERER", "S_DATA_DIR", "S_HUB_URL", "S_LOCAL_ONLY", "PLAYGROUND_LOCKED_EXAMPLE_ID", "SEMIO_APP_ROLE", "SEMIO_BUILD_TERMINAL"];

    fn text(value: &Json) -> String { if let Json::String(text) = value { text.clone() } else { String::new() } }
    fn number(value: &Json) -> f64 { if let Json::Number(number) = value { *number } else { 0.0 } }
    fn flag(value: &Json, key: &str) -> bool { matches!(value.get(key), Some(Json::Bool(true))) }
    fn object(entries: Vec<(&str, Json)>) -> Json { Json::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect()) }
    fn list(items: Vec<String>) -> Json { Json::Array(items.into_iter().map(Json::String).collect()) }
    fn pairs(value: &Json, key: &str) -> Vec<(String, String)> {
        match value.get(key) { Some(Json::Object(entries)) => entries.iter().map(|(name, item)| (name.clone(), match item { Json::Bool(held) => held.to_string(), Json::Number(count) => count.to_string(), other => text(other) })).collect(), _ => Vec::new() }
    }
    fn write(path: &Path, content: &str) -> Result<(), String> {
        if path.as_os_str().to_string_lossy().encode_utf16().count() > 256 { return Err(format!("portable fixture path capacity exceeded: {}", path.display())); }
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|error| format!("cannot create {}: {error}", parent.display()))?; }
        std::fs::write(path, content).map_err(|error| format!("cannot write {}: {error}", path.display()))
    }

    fn workspace(ctx: &Context, name: &str) -> Result<PathBuf, String> {
        let root = ctx.work_dir.join(name);
        let _ = std::fs::remove_dir_all(&root);
        for file in ctx.input_json(WORKSPACE)?.array("files") {
            let body = match file.get("json") { Some(json) => json.to_string(), None => file.str("text") };
            write(&root.join(file.str("path")), &body)?;
        }
        Ok(root)
    }

    fn discover(root: &Path) -> Registry { discover_with_catalog(root, &AtomicBool::new(false), Some(&root.join("catalog"))) }

    fn request(row: &Json) -> Request {
        Request { parameters: pairs(row, "parameters"), args: row.array("args").iter().map(text).collect(), env: pairs(row, "env") }
    }

    fn comparable(process: &Json, playground: bool, root: &str) -> Json {
        let mut env: Vec<(String, Json)> = process.array("env").iter().filter_map(|pair| { let pair = if let Json::Array(items) = pair { items.clone() } else { Vec::new() }; Some((text(pair.first()?), match pair.get(1)? { Json::String(value) => Json::String(value.strip_prefix(root).map_or(value.clone(), |rest| rest.trim_start_matches('/').to_string())), other => other.clone() })) }).filter(|(key, _)| !playground || PLAYGROUND_ENV.contains(&key.as_str())).collect();
        env.sort_by(|left, right| left.0.cmp(&right.0));
        let mut entries = vec![("commandId", Json::String(process.str("commandId"))), ("cmd", Json::String(process.str("cmd"))), ("args", Json::Array(process.array("args"))), ("cwd", Json::String(process.str("cwd"))), ("env", Json::Object(env))];
        if let Some(ready) = process.get("ready") { entries.push(("ready", ready.clone())); }
        object(entries)
    }

    fn shape(launch: &Json, root: &str) -> Json {
        let processes = launch.array("processes");
        object(vec![("processes", Json::Array(processes.iter().map(|process| comparable(process, process.str("commandId").starts_with("playground:"), root)).collect())), ("requires", Json::Array(launch.array("requires").iter().map(|required| shape(required, root)).collect()))])
    }

    pub fn launches(ctx: &Context, scenario: &str) -> Result<Outcome, String> {
        let root = workspace(ctx, &scenario[..3])?;
        let registry = discover(&root);
        let mut rows = Vec::new();
        for row in ctx.input_json(LAUNCHES)?.array("cases").iter().filter(|row| row.str("scenario") == scenario) {
            let id = row.str("id");
            let launch = registry.resolve_with(&id, &request(row), RunPolicy::default()).map_err(|error| format!("{id}: {error}"))?;
            let plan = parse_json(&registry.launch_plan_json(&launch).to_string())?;
            rows.push(object(vec![("id", Json::String(id)), ("parameters", Json::Object(pairs(row, "parameters").into_iter().map(|(key, value)| (key, Json::String(value))).collect())), ("shape", shape(&plan, &root.to_string_lossy())), ("stop", Json::String(plan.str("stop"))), ("group", plan.get("group").cloned().unwrap_or(Json::Null))]));
        }
        Ok(Outcome::projection(object(vec![("launches", Json::Array(rows))])))
    }

    pub fn listing(ctx: &Context) -> Result<Outcome, String> {
        let root = workspace(ctx, "lst")?;
        let registry = discover(&root);
        let mut ids: Vec<String> = registry.entries().iter().map(|entry| entry.id.clone()).collect();
        ids.sort();
        let mut tickets: Vec<(String, bool)> = registry.entries().iter().filter(|entry| entry.id.starts_with("repo:ticket.")).map(|entry| (entry.id.clone(), entry.listed)).collect();
        tickets.sort();
        let json = |id: &str| -> Result<Json, String> { parse_json(&registry.entry_json(registry.entries().iter().find(|entry| entry.id == id).ok_or_else(|| format!("no command {id}"))?).to_string()) };
        let ready = |id: &str| -> Result<Json, String> { let entry = json(id)?; let ready = entry.get("ready").ok_or_else(|| format!("{id} has no ready address"))?; let mut shown = vec![("port", ready.get("port").cloned().unwrap_or(Json::Null)), ("path", Json::String(ready.str("path")))]; if flag(ready, "printed") { shown.push(("printed", Json::Bool(true))); } Ok(object(shown)) };
        let shell: Vec<String> = json("playground:shell")?.array("parameters").iter().map(|parameter| parameter.str("id")).collect();
        Ok(Outcome::projection(object(vec![
            ("ids", list(ids.clone())),
            ("rootScriptsAreCommands", Json::Bool(ids.iter().any(|id| id.starts_with("script:")))),
            ("tickets", Json::Array(tickets.into_iter().map(|(id, listed)| object(vec![("id", Json::String(id)), ("listed", Json::Bool(listed))])).collect())),
            ("hubReady", ready("hub:dev")?),
            ("hubLongRunning", Json::Bool(flag(&json("hub:dev")?, "longRunning"))),
            ("buildLongRunning", Json::Bool(flag(&json("workspace:build")?, "longRunning"))),
            ("printerReady", ready("tool:workspace/printer")?),
            ("shellOffersTheCatalogParameters", Json::Bool(["renderer", "example", "user-slot", "hub", "data", "local-only"].iter().all(|id| shell.iter().any(|offered| offered == id)))),
        ])))
    }

    pub fn axes_by_verb(ctx: &Context) -> Result<Outcome, String> {
        let root = workspace(ctx, "axs")?;
        let registry = discover(&root);
        let mut rows = Vec::new();
        for id in ctx.input_json(LAUNCHES)?.array("axisTools").iter().map(text) {
            let entry = registry.entries().iter().find(|entry| entry.id == id).ok_or_else(|| format!("no command {id}"))?;
            rows.push(object(vec![("id", Json::String(id.clone())), ("parameters", list(registry.parameters(entry).iter().map(|parameter| parameter.id.clone()).collect()))]));
        }
        Ok(Outcome::projection(object(vec![("tools", Json::Array(rows))])))
    }

    pub fn refusals(ctx: &Context) -> Result<Outcome, String> {
        let root = workspace(ctx, "ref")?;
        let registry = discover(&root);
        let mut rows = Vec::new();
        for row in ctx.input_json(LAUNCHES)?.array("refusals").iter() {
            let id = row.str("id");
            let refusal = registry.resolve_with(&id, &request(row), RunPolicy::default()).err().ok_or_else(|| format!("{id} was not refused"))?;
            if !refusal.contains(&row.str("contains")) { return Err(format!("{id} was refused with {refusal:?}, expected it to contain {:?}", row.str("contains"))); }
            rows.push(object(vec![("id", Json::String(id)), ("refused", Json::Bool(true))]));
        }
        Ok(Outcome::projection(object(vec![("refusals", Json::Array(rows))])))
    }

    pub fn broken(ctx: &Context) -> Result<Outcome, String> {
        let document = ctx.input_json(LAUNCHES)?;
        let broken = document.get("broken").cloned().ok_or("the vector has no broken manifest")?;
        let root = workspace(ctx, "brk")?;
        let clean = discover(&root).check().is_empty();
        write(&root.join(broken.str("path")), &broken.get("manifest").map(Json::to_string).unwrap_or_default())?;
        let problems = discover(&root).check();
        let named = problems.iter().any(|problem| problem.file == broken.str("path") && problem.message.en.contains(&broken.str("contains")));
        if !named { return Err(format!("no problem names {} and {}: {:?}", broken.str("path"), broken.str("contains"), problems.iter().map(|problem| problem.render(Locale::En)).collect::<Vec<_>>())); }
        Ok(Outcome::projection(object(vec![("fixtureIsClean", Json::Bool(clean)), ("file", Json::String(broken.str("path"))), ("problem", Json::String(broken.str("contains"))), ("failing", Json::Bool(!problems.is_empty()))])))
    }

    pub fn ports(ctx: &Context) -> Result<Outcome, String> {
        let document = ctx.input_json(LAUNCHES)?;
        let spec = document.get("ports").cloned().ok_or("the vector has no port claims")?;
        let root = workspace(ctx, "prt")?;
        for project in spec.array("projects") {
            let tools: Vec<String> = project.array("tools").iter().map(|row| { let row = if let Json::Array(items) = row { items.clone() } else { Vec::new() }; format!(r#"{{"id":"{}","command":["x"],"continuous":true,"ready":{{"port":{}}}}}"#, text(&row[0]), number(&row[1])) }).collect();
            let targets: Vec<String> = project.array("targets").iter().map(|row| { let row = if let Json::Array(items) = row { items.clone() } else { Vec::new() }; format!(r#""{}":{{"continuous":true,"metadata":{{"semio":{{"dashboard":{{"ready":{{"port":{}}}}}}}}}}}"#, text(&row[0]), number(&row[1])) }).collect();
            write(&root.join(project.str("root")).join("📋️project.json"), &format!(r#"{{"name":"{}","targets":{{{}}},"metadata":{{"semio":{{"dashboard":{{"tools":[{}]}}}}}}}}"#, project.str("name"), targets.join(","), tools.join(",")))?;
        }
        let catalog = root.join("catalog").join("🚀️playgrounds.json");
        let rows = parse_json(&std::fs::read_to_string(&catalog).map_err(|error| error.to_string())?)?;
        let mut rows = if let Json::Array(items) = rows { items } else { Vec::new() };
        rows.push(spec.get("playground").cloned().ok_or("the vector has no playground")?);
        write(&catalog, &Json::Array(rows).to_string())?;
        let graph = root.join(semio_framework_repo_dashboard_registry::graph_file());
        let mut document = parse_json(&std::fs::read_to_string(&graph).map_err(|error| error.to_string())?)?;
        if let Json::Object(entries) = &mut document { entries.push(("errors".to_string(), list(vec![spec.str("pluginError")]))); }
        write(&graph, &document.to_string())?;
        let messages: Vec<String> = discover(&root).check().iter().map(|problem| problem.message.en.clone()).collect();
        let mut claimed: Vec<f64> = messages.iter().filter_map(|message| message.strip_prefix("port ")?.split_whitespace().next()?.parse().ok()).collect();
        claimed.sort_by(f64::total_cmp);
        let missing = messages.iter().filter(|message| message.contains("project graph does not have")).count();
        let reported = messages.iter().any(|message| message.contains(&spec.str("pluginError")));
        Ok(Outcome::projection(object(vec![("claimedPorts", Json::Array(claimed.into_iter().map(Json::Number).collect())), ("missingBuildTargets", Json::Number(missing as f64)), ("pluginErrorReported", Json::Bool(reported))])))
    }

    pub fn verbs(ctx: &Context) -> Result<Outcome, String> {
        let document = ctx.input_json(LAUNCHES)?;
        let usage = document.get("usage").cloned().ok_or("the vector has no usage expectations")?;
        let root = workspace(ctx, "vrb")?;
        let mut refused = Vec::new();
        for verb in usage.array("unknown").iter().map(text) {
            let code = semio_framework_repo_dashboard::run_selected(&[verb.clone()], Some(&root));
            refused.push(object(vec![("verb", Json::String(verb)), ("code", Json::Number(f64::from(code)))]));
        }
        let mut texts = Vec::new();
        for (language, help) in [("en", semio_framework_repo_dashboard::usage::USAGE_EN), ("de", semio_framework_repo_dashboard::usage::USAGE_DE)] {
            let names: Vec<Json> = usage.array("verbs").iter().map(|verb| Json::Bool(help.contains(&format!("repo dashboard {}", text(verb))))).collect();
            texts.push(object(vec![("language", Json::String(language.to_string())), ("verbsNamed", Json::Array(names)), ("flagNamed", Json::Bool(help.contains("repo dashboard [--language"))), ("closingNamed", if language == "en" { Json::Bool(help.contains(&usage.str("closing"))) } else { Json::Null }), ("repeatedPrefix", Json::Bool(help.contains("repo dashboard dashboard")))]));
        }
        Ok(Outcome::projection(object(vec![("refused", Json::Array(refused)), ("usage", Json::Array(texts))])))
    }

    pub fn process_axes(ctx: &Context) -> Result<Outcome, String> {
        let document = ctx.input_json(AXES)?;
        let mut accepted = Vec::new();
        for (name, rows) in [("accepted", document.array("accepted")), ("rejected", document.array("rejected"))] {
            for (index, scope) in rows.iter().enumerate() {
                let root = ctx.work_dir.join(format!("axes-{name}-{index}"));
                let _ = std::fs::remove_dir_all(&root);
                let parameter = format!(r#"{{"id":"scope","kind":"text","appliesTo":{},"valueEnv":"SCOPE_VALUE"}}"#, scope.to_string());
                write(&root.join("📋️project.json"), &manifest(&parameter, "build"))?;
                write(&root.join("catalog").join("🚀️playgrounds.json"), "[]")?;
                accepted.push(object(vec![("set", Json::String(name.to_string())), ("index", Json::Number(index as f64)), ("accepted", Json::Bool(discover(&root).problems().is_empty()))]));
            }
        }
        let mut offered = Vec::new();
        for (index, row) in document.array("cases").iter().enumerate() {
            let root = ctx.work_dir.join(format!("axes-case-{index}"));
            let _ = std::fs::remove_dir_all(&root);
            let parameter = row.get("parameter").map(Json::to_string).unwrap_or_default();
            write(&root.join("📋️project.json"), &manifest(&parameter, &row.str("verb")))?;
            write(&root.join("catalog").join("🚀️playgrounds.json"), r#"[{"variant":"scope","pluginId":"scope","cratePath":"scope","aliases":[],"ports":{"react":7100,"wgpu":7101},"examples":[]}]"#)?;
            let registry = discover(&root);
            let id = match row.str("command").as_str() { "tool" => "tool:workspace/subject", "playground" => "playground:scope", _ => "workspace:subject" };
            let entry = registry.entries().iter().find(|entry| entry.id == id).ok_or_else(|| format!("no command {id}"))?;
            offered.push(object(vec![("index", Json::Number(index as f64)), ("offered", Json::Bool(registry.parameters(entry).iter().any(|parameter| parameter.id == "scope")))]));
        }
        Ok(Outcome::projection(object(vec![("scopes", Json::Array(accepted)), ("cases", Json::Array(offered))])))
    }

    pub fn aliases(ctx: &Context) -> Result<Outcome, String> {
        let contract = ctx.input_json(ALIASES)?;
        let rows = |value: &Json| -> Vec<[String; 2]> { match value { Json::Array(items) => items.iter().map(|row| match row { Json::Array(pair) => [text(&pair[0]), text(&pair[1])], _ => [String::new(), String::new()] }).collect(), _ => Vec::new() } };
        let graph = rows(contract.get("graph").ok_or("the vector has no graph")?);
        let mut cases = Vec::new();
        for (index, row) in contract.array("cases").iter().enumerate() {
            let (projects, conflicts) = fold_projects(&graph, &rows(row.get("manifests").ok_or("the case has no manifests")?));
            cases.push(object(vec![("index", Json::Number(index as f64)), ("projects", Json::Array(projects.into_iter().map(|[name, root]| Json::Array(vec![Json::String(name), Json::String(root)])).collect())), ("conflicts", Json::Number(conflicts as f64))]));
        }
        Ok(Outcome::projection(object(vec![("cases", Json::Array(cases))])))
    }

    pub fn publication(ctx: &Context) -> Result<Outcome, String> {
        let contract = ctx.input_json(PUBLICATION)?;
        let mut cases = Vec::new();
        for (index, case) in contract.array("cases").iter().enumerate() {
            let root = workspace(ctx, &format!("p{index}"))?;
            if flag(case, "warm") { registry(&root); }
            if let Some(addition @ Json::Object(_)) = case.get("addition") { write(&root.join(addition.str("path")), &addition.get("manifest").map(Json::to_string).unwrap_or_default())?; }
            let count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let observed = count.clone();
            let job = start_projected(&root, false, dashboard_registry::Locale::En, move |registry, _| { observed.fetch_add(1, std::sync::atomic::Ordering::Relaxed); Some(registry) });
            let mut phases = Vec::new();
            loop {
                match job.receiver.recv_timeout(std::time::Duration::from_secs(30)).map_err(|error| error.to_string())? {
                    Update::Ready(registry, phase) => phases.push((phase, registry)),
                    Update::Failed(error) => return Err(error),
                    Update::Finished => break,
                }
            }
            let generations: Vec<usize> = std::iter::once(0).chain((1..phases.len()).scan(0, |generation, position| { if !std::sync::Arc::ptr_eq(&phases[position - 1].1, &phases[position].1) { *generation += 1; } Some(*generation) })).collect();
            cases.push(object(vec![("name", Json::String(case.str("name"))), ("phases", list(phases.iter().map(|(phase, _)| phase.clone()).collect())), ("generation", Json::Array(generations.iter().map(|generation| Json::Number(*generation as f64)).collect())), ("projections", Json::Number(count.load(std::sync::atomic::Ordering::Relaxed) as f64)), ("shared", Json::Bool(std::sync::Arc::ptr_eq(&phases[0].1, &phases[phases.len() - 1].1)))]));
        }
        Ok(Outcome::projection(object(vec![("cases", Json::Array(cases))])))
    }

    fn manifest(parameter: &str, verb: &str) -> String {
        format!(r#"{{"name":"workspace","targets":{{"subject":{{"metadata":{{"semio":{{"dashboard":{{"verb":"{verb}"}}}}}}}}}},"metadata":{{"semio":{{"dashboard":{{"parameters":[{parameter}],"tools":[{{"id":"subject","verb":"{verb}","command":["bun","--version"]}}]}}}}}}}}"#)
    }
}

/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let adapter = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let adapter = adapter
        .subject("the-registry-lists-exactly-the-commands-its-sources-declare", subject::listing)
        .subject("a-selection-resolves-to-the-launch-the-declarations-state", |ctx| subject::launches(ctx, "resolve"))
        .subject("global-axes-reach-tools-by-verb-and-nx-flags-stay-with-nx", subject::axes_by_verb)
        .subject("requirements-and-compound-members-pin-parameters-and-environment", |ctx| subject::launches(ctx, "pins"))
        .subject("playground-facts-come-from-the-catalog-row-of-the-plugin", |ctx| subject::launches(ctx, "playground"))
        .subject("free-extra-environment-and-arguments-reach-the-launch", |ctx| subject::launches(ctx, "extra"))
        .subject("a-selection-the-declarations-do-not-allow-is-refused-before-anything-starts", subject::refusals)
        .subject("declarations-that-break-the-schema-are-reported-with-their-file", subject::broken)
        .subject("two-services-never-claim-one-port-and-the-graph-is-whole", subject::ports)
        .subject("semio-has-only-the-dashboard-verbs", subject::verbs)
        .subject("a-process-time-limit-reaches-every-authored-command-verb", subject::process_axes)
        .subject("project-aliases-follow-manifest-ownership", subject::aliases)
        .subject("an-unchanged-catalogue-keeps-its-projection-across-discovery", subject::publication);
    adapter
}
