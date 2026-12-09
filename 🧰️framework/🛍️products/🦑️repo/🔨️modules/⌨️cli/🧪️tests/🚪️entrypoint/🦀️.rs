//! 🚪️ Rust subject of the entrypoint case: `plan_native_entrypoint` of the `repo-cli` crate selects the route and the argument vector of every committed vector. Gated behind the `sut` feature like every subject, so the oracle role never links the crate under test.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the SQLite reference whose projections these are compared with
//! @see ../../🧭️repo-cli/🚪️entrypoint/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_repo_cli::repo_cli::entrypoint::plan_native_entrypoint;
    use semio_repo_test_host::{Context, Json, Outcome};

    const VECTORS: &str = "shared://🚪️entrypoint/🔣️.json";

    /// 🍕️ The strings of an array member.
    fn strings(value: &Json, key: &str) -> Vec<String> {
        value.array(key).into_iter().map(|item| match item { Json::String(text) => text, other => other.to_string() }).collect()
    }

    /// 🧭️ The route group a vector belongs to: the explicit OS MCP vectors, the script vectors, everything else.
    fn group(vector: &Json) -> &'static str {
        let expected = vector.get("native").unwrap_or(vector);
        if strings(vector, "argv").first().is_some_and(|word| word == "dev") {
            "os-mcp"
        } else if expected.str("kind") == "script" {
            "script"
        } else {
            "tail"
        }
    }

    /// 🗺️ The route and arguments the crate plans for every vector of the group, keyed by vector id.
    fn routed(ctx: &Context, wanted: &str) -> Result<Outcome, String> {
        let document = ctx.input_json(VECTORS)?;
        let mut rows: Vec<(String, Json)> = Vec::new();
        for vector in document.array("vectors") {
            if group(&vector) != wanted {
                continue;
            }
            let plan = plan_native_entrypoint(&strings(&vector, "argv"));
            rows.push((vector.str("id"), Json::Object(vec![
                ("kind".to_string(), Json::String(plan.kind.to_string())),
                ("arguments".to_string(), Json::Array(plan.arguments.into_iter().map(Json::String).collect())),
            ])));
        }
        if rows.is_empty() {
            return Err(format!("{VECTORS} carries no {wanted} vector"));
        }
        Ok(Outcome::projection(Json::Object(rows)))
    }

    /// 🏗️ Build, mcp, dashboard and domain vectors.
    pub fn build_commands_preserve_argument_tail(ctx: &Context) -> Result<Outcome, String> {
        routed(ctx, "tail")
    }

    /// 🔌️ The explicit `dev mcp stdio os` vectors and their neighbours.
    pub fn os_mcp_route_keeps_its_arguments(ctx: &Context) -> Result<Outcome, String> {
        routed(ctx, "os-mcp")
    }

    /// 📜️ The script vectors.
    pub fn script_route_keeps_every_argument(ctx: &Context) -> Result<Outcome, String> {
        routed(ctx, "script")
    }
}

/// 🔌️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let adapter = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let adapter = adapter
        .subject("build-commands-preserve-argument-tail", subject::build_commands_preserve_argument_tail)
        .subject("os-mcp-route-keeps-its-arguments", subject::os_mcp_route_keeps_its_arguments)
        .subject("script-route-keeps-every-argument", subject::script_route_keeps_every_argument);
    adapter
}
