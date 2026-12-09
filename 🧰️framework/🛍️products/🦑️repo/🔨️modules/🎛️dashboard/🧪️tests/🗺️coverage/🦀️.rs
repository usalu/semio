//! 🗺️ Subject adapter of the coverage case: the inventory crate discovers the registry of a frozen workspace from its sources
//! alone and the registry crate lists, checks and resolves every command in process, the way `semio commands` and
//! `semio run --dry-run` do.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts
//! @see ../../📚️inventory/🦀️.rs
//! @see ../../🎮️registry/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_repo_dashboard_inventory::discover_with_catalog;
    use semio_framework_repo_dashboard_registry::{Registry, Request};
    use semio_repo_test_host::{parse_json, Context, Json, Outcome};
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicBool;

    const VECTORS: &str = "shared://🗺️coverage/🔣️.json";
    const WORKSPACE: &str = "shared://🎮️registry/🏗️workspace.json";
    const PLAYGROUND_ENTRY: &str = "<playground-entry>";

    /// 🔠️ An object from named members.
    fn object(members: Vec<(&str, Json)>) -> Json { Json::Object(members.into_iter().map(|(name, value)| (name.to_string(), value)).collect()) }

    /// 🔤️ A string value.
    fn text(value: &str) -> Json { Json::String(value.to_string()) }

    /// 📚️ An array of strings.
    fn words(values: impl IntoIterator<Item = String>) -> Json { Json::Array(values.into_iter().map(Json::String).collect()) }

    /// 🔢️ A number.
    fn number(value: usize) -> Json { Json::Number(value as f64) }

    /// 🧱️ Writes the frozen workspace into a fresh directory below the work directory.
    fn materialise(ctx: &Context<'_>) -> Result<PathBuf, String> {
        let root = ctx.work_dir.join("workspace");
        let _ = std::fs::remove_dir_all(&root);
        for file in ctx.input_json(WORKSPACE)?.array("files") {
            let target = file.str("path").split('/').fold(root.clone(), |path, part| path.join(part));
            let content = match file.get("json") { Some(document) => document.to_string(), None => file.str("text") };
            std::fs::create_dir_all(target.parent().ok_or("a file has no parent")?).map_err(|error| error.to_string())?;
            std::fs::write(&target, content).map_err(|error| format!("{}: {error}", target.display()))?;
        }
        Ok(root)
    }

    /// 🧭️ The registry the inventory discovers from the sources of a workspace.
    fn registry(root: &Path) -> Registry { discover_with_catalog(root, &AtomicBool::new(false), Some(&root.join("catalog"))) }

    /// 🪞️ One serde value of the registry as a host document.
    fn document(value: impl ToString) -> Result<Json, String> { parse_json(&value.to_string()) }

    /// 🔣️ Every command as `#/$defs/RegistryEntry` describes it.
    fn entries(registry: &Registry) -> Result<Vec<Json>, String> { registry.entries().iter().map(|entry| document(registry.entry_json(entry))).collect() }

    /// 🏷️ A member of a document as text.
    fn member(row: &Json, key: &str) -> String { row.str(key) }

    /// 🧮️ The ids and kinds of the commands the sources declare, repository commands apart.
    fn sources(rows: &[Json]) -> BTreeMap<String, String> { rows.iter().filter(|row| member(row, "kind") != "repo").map(|row| (member(row, "id"), member(row, "kind"))).collect() }

    /// 🎚️ The parameters a command needs a value for and the value a developer would pick first.
    fn required(row: &Json) -> Vec<(String, String)> {
        row.array("parameters").iter().filter(|parameter| matches!(parameter.get("required"), Some(Json::Bool(true))) && parameter.get("default").is_none()).map(|parameter| {
            let first = parameter.array("values").first().map(|value| match value { Json::String(text) => text.clone(), other => other.str("id") });
            let kind = member(parameter, "kind");
            (member(parameter, "id"), first.unwrap_or_else(|| if kind == "flag" { "true".into() } else { "1".into() }))
        }).collect()
    }

    /// 🧽️ The spellings of one launch that mean the same.
    fn normal(word: &str) -> Vec<String> {
        match word.strip_prefix("--projects=") { Some(rest) => vec!["-p".into(), rest.replace('\\', "/")], None => vec![word.replace('\\', "/")] }
    }

    /// 🏷️ Whether an argument list names the entry target of a playground variant.
    fn playground_entry(args: &[String]) -> bool {
        args.len() == 3 && args[0] == "repo" && args[1] == "run" && (args[2].starts_with("@semio-tech/framework-os-dev:") && (args[2].ends_with("-react-dev") || args[2].ends_with("-wgpu-dev")) || args[2] == "@semio-tech/framework-renderer-wgpu:native")
    }

    /// 🔬️ One process of a launch as the projection states it, the workspace written as `<workspace>`.
    fn project_process(roots: &[String], item: &Json, policy: &[String]) -> Json {
        let hide = |text: &str| roots.iter().fold(text.to_string(), |shown, root| shown.replace(root.as_str(), "<workspace>"));
        let strings = |key: &str| item.array(key).iter().map(|value| match value { Json::String(text) => text.clone(), _ => String::new() }).collect::<Vec<_>>();
        let args = strings("args");
        let args = if item.str("commandId").starts_with("playground:") && playground_entry(&args) { vec!["repo".into(), "run".into(), PLAYGROUND_ENTRY.into()] } else { args.iter().flat_map(|word| normal(word)).map(|word| hide(&word)).collect() };
        let mut env: Vec<(String, String)> = item.array("env").iter().filter_map(|pair| match pair { Json::Array(pair) => match pair.as_slice() { [Json::String(key), Json::String(value)] => Some((key.clone(), hide(value).replace('\\', "/"))), _ => None }, _ => None }).filter(|(key, _)| !policy.contains(key)).collect();
        env.sort();
        let ready = match item.get("ready") { Some(ready) => object(vec![("port", ready.get("port").cloned().unwrap_or(Json::Null)), ("path", text(&ready.str("path")))]), None => Json::Null };
        object(vec![("cmd", text(&item.str("cmd"))), ("args", words(args)), ("cwd", text(&item.str("cwd"))), ("env", Json::Array(env.into_iter().map(|(key, value)| Json::Array(vec![Json::String(key), Json::String(value)])).collect())), ("ready", ready)])
    }

    /// 🧭️ The vectors of the case.
    fn vectors(ctx: &Context<'_>) -> Result<Json, String> { ctx.input_json(VECTORS) }

    /// 🗂️ Every listed command, kind by kind.
    pub fn listed(ctx: &Context<'_>) -> Result<Outcome, String> {
        let registry = registry(&materialise(ctx)?);
        let found = sources(&entries(&registry)?);
        let kinds: BTreeMap<&str, usize> = found.values().fold(BTreeMap::new(), |mut counts, kind| { *counts.entry(kind.as_str()).or_default() += 1; counts });
        Ok(Outcome::projection(object(vec![("ids", Json::Object(found.iter().map(|(id, kind)| (id.clone(), text(kind))).collect())), ("kinds", Json::Object(kinds.into_iter().map(|(kind, count)| (kind.to_string(), number(count))).collect()))])))
    }

    /// 🕸️ The published graph as the registry read it.
    pub fn graph(ctx: &Context<'_>) -> Result<Outcome, String> {
        let registry = registry(&materialise(ctx)?);
        let mut ids: BTreeMap<String, usize> = BTreeMap::new();
        for entry in registry.entries() { *ids.entry(entry.id.clone()).or_default() += 1; }
        let duplicates: Vec<String> = ids.into_iter().filter(|(_, count)| *count > 1).map(|(id, _)| id).collect();
        let fixtures: Vec<String> = registry.entries().iter().filter(|entry| entry.owner.iter().any(|part| part.trim_start_matches(|c: char| !c.is_alphanumeric()).eq_ignore_ascii_case("fixtures"))).map(|entry| entry.id.split(':').next().unwrap_or("").to_string()).collect();
        Ok(Outcome::projection(object(vec![("published", Json::Bool(!registry.graph_unpublished())), ("errors", words(registry.problems().iter().map(|problem| problem.file.clone()))), ("fixtureProjects", words(fixtures)), ("duplicateEntries", words(duplicates))])))
    }

    /// 🩺️ The whole-workspace check.
    pub fn check(ctx: &Context<'_>) -> Result<Outcome, String> {
        let registry = registry(&materialise(ctx)?);
        let problems: Vec<String> = registry.check().iter().map(|problem| format!("{}: {}", problem.file, problem.at)).collect();
        Ok(Outcome::projection(object(vec![("problems", words(problems)), ("sourceCommands", number(sources(&entries(&registry)?).len()))])))
    }

    /// ✅️ Declarations the registry refused.
    pub fn declarations(ctx: &Context<'_>) -> Result<Outcome, String> {
        let registry = registry(&materialise(ctx)?);
        Ok(Outcome::projection(object(vec![("invalid", words(registry.problems().iter().map(|problem| format!("{}: {}", problem.file, problem.at))))])))
    }

    /// 🔗️ Commands whose references the registry cannot resolve.
    pub fn references(ctx: &Context<'_>) -> Result<Outcome, String> {
        let registry = registry(&materialise(ctx)?);
        let mut dangling = Vec::new();
        for row in entries(&registry)?.iter().filter(|row| member(row, "kind") != "repo") {
            if let Err(error) = registry.resolve(&member(row, "id"), &Request::with_parameters(required(row))) { dangling.push(format!("{}: {error}", member(row, "id"))); }
        }
        Ok(Outcome::projection(object(vec![("dangling", words(dangling))])))
    }

    /// 🧩️ Configurations of targets, resolved by their colon ids.
    pub fn configurations(ctx: &Context<'_>) -> Result<Outcome, String> {
        let registry = registry(&materialise(ctx)?);
        let mut resolved = BTreeMap::new();
        for row in entries(&registry)?.iter().filter(|row| member(row, "kind") == "target") {
            for parameter in row.array("parameters").iter().filter(|parameter| member(parameter, "origin") == "configuration") {
                for value in parameter.array("values") {
                    let Json::String(configuration) = value else { continue };
                    let id = format!("{}:{configuration}", member(row, "id"));
                    let launch = registry.resolve(&id, &Request::with_parameters(required(row)))?;
                    let launch = document(registry.launch_plan_json(&launch))?;
                    let processes = launch.array("processes");
                    let named = processes.last().is_some_and(|last| last.array("args").iter().any(|word| matches!(word, Json::String(text) if *text == id)));
                    resolved.insert(id, object(vec![("resolves", Json::Bool(true)), ("namesTheConfiguration", Json::Bool(named))]));
                }
            }
        }
        Ok(Outcome::projection(object(vec![("configurations", Json::Object(resolved.into_iter().collect()))])))
    }

    /// 🚀️ Every command resolved with the parameters its declaration requires.
    pub fn launches(ctx: &Context<'_>) -> Result<Outcome, String> {
        let root = materialise(ctx)?;
        let registry = registry(&root);
        let policy: Vec<String> = vectors(ctx)?.array("policyEnv").iter().map(|word| match word { Json::String(text) => text.clone(), _ => String::new() }).collect();
        let mut shown = vec![root.display().to_string()];
        if let Ok(real) = std::fs::canonicalize(&root) { shown.push(real.display().to_string()); }
        shown.sort_by_key(|path| std::cmp::Reverse(path.len()));
        shown.dedup();
        let mut launches = BTreeMap::new();
        for row in entries(&registry)?.iter().filter(|row| member(row, "kind") != "repo") {
            let id = member(row, "id");
            let launch = registry.resolve(&id, &Request::with_parameters(required(row))).map_err(|error| format!("{id}: {error}"))?;
            let plan = document(registry.launch_plan_json(&launch))?;
            let processes = plan.array("processes");
            let compound = member(row, "kind") == "compound";
            let chosen: Vec<&Json> = if compound { processes.iter().collect() } else { processes.last().into_iter().collect() };
            let requires: Vec<String> = plan.array("requires").iter().map(|required| member(required, "commandId")).collect();
            let mut members = vec![("processes", Json::Array(chosen.into_iter().map(|item| project_process(&shown, item, &policy)).collect()))];
            if compound { members.push(("stop", text(&plan.str("stop")))); } else { members.push(("requires", words(requires))); }
            launches.insert(id, object(members));
        }
        Ok(Outcome::projection(object(vec![("launches", Json::Object(launches.into_iter().collect()))])))
    }

    /// 🚪️ The ports commands claim to be ready on.
    pub fn ports(ctx: &Context<'_>) -> Result<Outcome, String> {
        let registry = registry(&materialise(ctx)?);
        let documented: Vec<String> = match vectors(ctx)?.get("portSharing") { Some(Json::Object(rows)) => rows.iter().map(|(port, _)| port.clone()).collect(), _ => Vec::new() };
        let mut claims: BTreeMap<usize, Vec<String>> = BTreeMap::new();
        for row in entries(&registry)?.iter().filter(|row| !matches!(member(row, "kind").as_str(), "ticket" | "repo")) {
            if let Some(Json::Number(port)) = row.get("ready").and_then(|ready| ready.get("port")) { claims.entry(*port as usize).or_default().push(member(row, "id")); }
        }
        for ids in claims.values_mut() { ids.sort(); }
        let shared: Vec<usize> = claims.iter().filter(|(_, ids)| ids.len() > 1).map(|(port, _)| *port).collect();
        Ok(Outcome::projection(object(vec![
            ("claims", Json::Array(claims.iter().map(|(port, ids)| object(vec![("port", number(*port)), ("ids", words(ids.clone()))])).collect())),
            ("shared", Json::Array(shared.iter().map(|port| number(*port)).collect())),
            ("undocumented", Json::Array(shared.iter().filter(|port| !documented.contains(&port.to_string())).map(|port| number(*port)).collect())),
        ])))
    }
}

/// 🧭️ Registration entry point the generated host calls; the independent resolver is the TypeScript adapter.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("every-source-command-is-listed-and-nothing-else", subject::listed)
        .subject("the-published-graph-has-no-errors-and-no-fixture-project", subject::graph)
        .subject("the-workspace-check-reports-zero-problems", subject::check)
        .subject("every-declaration-is-valid-against-the-registry-schema", subject::declarations)
        .subject("every-reference-names-something-that-exists", subject::references)
        .subject("every-target-configuration-resolves-through-its-colon-id", subject::configurations)
        .subject("every-command-resolves-to-the-launch-the-oracle-states", subject::launches)
        .subject("every-ready-port-is-unique-or-documented-as-shared", subject::ports);
    built
}
