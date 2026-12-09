//! 📝️ The human-readable table of a latency run: per tool the move percentiles and the commit p95 on both models, the ten slowest tools and the violations.

use serde_json::Value;

fn ms(micros: u64) -> String {
    format!("{:.2}", micros as f64 / 1000.0)
}

fn stat(run: Option<&Value>, key: &str) -> u64 {
    run.and_then(|run| run["stats"][key].as_u64()).unwrap_or(0)
}

fn cells(run: Option<&Value>) -> String {
    match run {
        None => "- | - | - | -".to_string(),
        Some(_) => format!("{} | {} | {} | {}", ms(stat(run, "moveP50Micros")), ms(stat(run, "moveP95Micros")), ms(stat(run, "moveMaxMicros")), ms(stat(run, "commitP95Micros"))),
    }
}

/// 📊️ The markdown report of `results` (`bim.tool-latency.results/v1`) with the rendered `violations`.
pub fn markdown(results: &Value, violations: &[String]) -> String {
    let runs = results["runs"].as_array().cloned().unwrap_or_default();
    let tools: Vec<String> = runs.iter().filter_map(|run| run["tool"].as_str()).fold(Vec::new(), |mut seen, tool| {
        if !seen.iter().any(|known| known == tool) {
            seen.push(tool.to_string());
        }
        seen
    });
    let of = |model: &str, tool: &str| runs.iter().find(|run| run["model"] == model && run["tool"] == tool);
    let mut out = String::new();
    out.push_str(&format!("# BIM tool interaction latency\n\nProfile `{}`, {} moves per hover, {} storeys in the large model, debug assertions {}.\n\n", results["profile"].as_str().unwrap_or("?"), results["environment"]["moves"], results["environment"]["storeys"], results["environment"]["debugAssertions"]));
    out.push_str(&format!("Budget: move p95 <= {} ms, move max <= {} ms, first move <= {} ms, commit p95 <= {} ms, large median <= small median x {} (floor {} ms).\n\n", results["budget"]["perMoveP95Ms"], results["budget"]["perMoveMaxMs"], results["budget"]["firstMoveMaxMs"], results["budget"]["commitP95Ms"], results["budget"]["scalingFactor"], results["budget"]["scalingFloorMs"]));
    for (name, model) in results["models"].as_object().into_iter().flatten() {
        out.push_str(&format!("- `{name}`: {} (load {} ms, warm-up {} ms)\n", model["counts"], model["loadMillis"], model["warmupMillis"]));
    }
    out.push_str("\nAll times in milliseconds, one pointer move including the render of the window body.\n\n| Tool | house p50 | house p95 | house max | house commit p95 | large p50 | large p95 | large max | large commit p95 |\n|---|---|---|---|---|---|---|---|---|\n");
    for tool in &tools {
        out.push_str(&format!("| {tool} | {} | {} |\n", cells(of("house", tool)), cells(of("large", tool))));
    }
    let mut slowest: Vec<(u64, String)> = runs.iter().filter(|run| run["model"] == "large").map(|run| (stat(Some(run), "moveP95Micros"), run["tool"].as_str().unwrap_or_default().to_string())).collect();
    slowest.sort_by(|a, b| b.cmp(a));
    out.push_str("\n## Ten slowest tools by large-model move p95\n\n");
    for (micros, tool) in slowest.iter().take(10) {
        out.push_str(&format!("- {tool}: {} ms\n", ms(*micros)));
    }
    out.push_str(&format!("\n## Violations ({})\n\n", violations.len()));
    for violation in violations {
        out.push_str(&format!("- {violation}\n"));
    }
    out
}
