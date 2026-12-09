//! 🦀️ Rust subject for the MCP build surface. Derives the tools from the embedded catalogue and policy and projects only what a client can observe, so the TypeScript oracle can project the very same shape.

use semio_framework_repo_mcp as mcp;
use semio_repo_test_host::{parse_json, Adapter, Context, Json, Outcome};

//#region 🔖️Support

fn surface() -> Result<mcp::BuildSurface, String> { mcp::BuildSurface::embedded().map_err(|error| error.to_string()) }

fn text(value: &str) -> Json { Json::String(value.to_string()) }

fn names(values: impl Iterator<Item = String>) -> Json { Json::Array(values.map(|value| Json::String(value)).collect()) }

fn object(entries: Vec<(&str, Json)>) -> Json { Json::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect()) }

fn sorted(mut values: Vec<String>) -> Vec<String> { values.sort(); values }

//#endregion 🔖️Support

//#region 🔖️Scenarios

/// 🧰️ The derived tool names; coverage is checked while deriving, so a gap would be a derivation error.
fn tool_set(_ctx: &Context) -> Result<Outcome, String> {
    let surface = surface()?;
    Ok(Outcome::projection(object(vec![
        ("tools", names(sorted(surface.tools.iter().map(|tool| tool.schema.name.clone()).collect()).into_iter())),
        ("uncovered", Json::Array(Vec::new())),
    ])))
}

/// ⚖️ The verdict of every golden argument vector.
fn argument_verdicts(ctx: &Context) -> Result<Outcome, String> {
    let surface = surface()?;
    let golden = parse_json(&String::from_utf8_lossy(&ctx.input_bytes("shared://🏗️build-surface.json")?))?;
    let verdicts = golden.array("vectors").iter().map(|vector| {
        let tool = surface.tools.iter().find(|tool| tool.schema.name == vector.str("tool")).ok_or_else(|| format!("no tool {}", vector.str("tool")))?;
        let arguments = vector.get("arguments").map_or("null".to_string(), Json::to_string);
        Ok(object(vec![("id", text(&vector.str("id"))), ("valid", Json::Bool(tool.plan_text(&arguments, &surface.policy).is_ok()))]))
    }).collect::<Result<Vec<_>, String>>()?;
    Ok(Outcome::projection(Json::Array(verdicts)))
}

/// 🕸️ The graph queries default to the sealed graph and ask for JSON.
fn queries_read_the_sealed_graph(_ctx: &Context) -> Result<Outcome, String> {
    let surface = surface()?;
    let rows = ["show_projects", "show_project", "show_targets", "graph"].iter().map(|name| {
        let tool = surface.tools.iter().find(|tool| tool.schema.name == *name).ok_or_else(|| format!("no tool {name}"))?;
        let default = tool.schema.input_schema.properties.get("graph_policy").and_then(|schema| schema.default_value.as_ref()).map(|value| value.to_string());
        Ok(object(vec![("tool", text(name)), ("graphPolicyDefault", default.map_or(Json::Null, |value| text(value.trim_matches('"')))), ("bindsJson", Json::Bool(tool.bound.contains_key("--json")))]))
    }).collect::<Result<Vec<_>, String>>()?;
    Ok(Outcome::projection(Json::Array(rows)))
}

/// 🪪️ A call runs under the agent that made it and sets no per-tool identity variable.
fn agent_attribution(_ctx: &Context) -> Result<Outcome, String> {
    let surface = surface()?;
    let tool = surface.tools.iter().find(|tool| tool.schema.name == "run").ok_or("no tool run")?;
    let invocation = tool.plan_text(r#"{"target":"a:b","agent":"alpha"}"#, &surface.policy)?;
    let identity = &surface.policy.identity;
    Ok(Outcome::projection(object(vec![
        ("argument", text(&identity.argument)),
        ("sessionVariable", text(&identity.environment.session)),
        ("agentOfCall", text(&invocation.agent)),
        ("callSetsSessionVariable", Json::Bool(invocation.environment.contains_key(&identity.environment.session))),
        ("stripped", names(surface.policy.strip.iter().cloned())),
    ])))
}

/// 🛑️ The bounds a cancelled child lives by.
fn cancellation(_ctx: &Context) -> Result<Outcome, String> {
    let limits = surface()?.policy.limits;
    Ok(Outcome::projection(object(vec![
        ("cancelGraceMs", Json::Number(limits.cancel_grace_ms as f64)),
        ("progressIntervalMs", Json::Number(limits.progress_interval_ms as f64)),
        ("heartbeatMs", Json::Number(limits.heartbeat_ms as f64)),
    ])))
}

/// 🧭️ The tools of native-owned operations, which run through the installed native entry.
fn native_owner(_ctx: &Context) -> Result<Outcome, String> {
    let surface = surface()?;
    let of = |native: bool| names(sorted(surface.tools.iter().filter(|tool| tool.native == native).map(|tool| tool.schema.name.clone()).collect()).into_iter());
    Ok(Outcome::projection(object(vec![("nativeTools", of(true)), ("ownTools", of(false))])))
}

/// ⏱️ The tools that declare a lease priority.
fn lease_priority(_ctx: &Context) -> Result<Outcome, String> {
    let surface = surface()?;
    let declared = |tool: &&mcp::BuildTool| !tool.priority.is_empty();
    Ok(Outcome::projection(object(vec![
        ("variable", text(&surface.policy.priority.variable)),
        ("background", names(sorted(surface.tools.iter().filter(declared).filter(|tool| tool.priority == "background").map(|tool| tool.schema.name.clone()).collect()).into_iter())),
        ("others", names(sorted(surface.tools.iter().filter(declared).filter(|tool| tool.priority != "background").map(|tool| tool.schema.name.clone()).collect()).into_iter())),
    ])))
}

//#endregion 🔖️Scenarios

//#region 🔖️Registration

/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    Adapter::new("rust")
        .subject("tool-set", tool_set)
        .subject("argument-verdicts", argument_verdicts)
        .subject("queries-read-the-sealed-graph", queries_read_the_sealed_graph)
        .subject("agent-attribution", agent_attribution)
        .subject("cancellation", cancellation)
        .subject("native-owner", native_owner)
        .subject("lease-priority", lease_priority)
}

//#endregion 🔖️Registration
