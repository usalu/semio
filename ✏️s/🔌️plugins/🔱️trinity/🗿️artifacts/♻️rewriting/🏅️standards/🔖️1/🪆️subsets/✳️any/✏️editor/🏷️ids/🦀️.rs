//! 🏷️ Rewriting editor ids: controller, surface, body and window identifiers every window, panel and command shares.



//#region 🔖️Constants
pub const TRINITY_REWRITING_PLAY_CONTROLLER_ID: &str = "trinity-rewriting-play";
pub const TRINITY_REWRITING_PLAY_SURFACE_BEFORE: &str = "trinity.rewriting.before";
pub const TRINITY_REWRITING_PLAY_SURFACE_AFTER: &str = "trinity.rewriting.after";
pub const TRINITY_REWRITING_PLAY_SURFACE_LHS: &str = "trinity.rewriting.lhs";
pub const TRINITY_REWRITING_PLAY_SURFACE_RHS: &str = "trinity.rewriting.rhs";
pub const TRINITY_REWRITING_PLAY_SURFACE_JACK: &str = "trinity.rewriting.jack";
pub const TRINITY_REWRITING_PLAY_SURFACE_EXPRESSION: &str = "trinity.rewriting.expression";
pub const TRINITY_REWRITING_PLAY_BODY_BEFORE: &str = "trinity.rewriting.play.before";
pub const TRINITY_REWRITING_PLAY_BODY_AFTER: &str = "trinity.rewriting.play.after";
pub const TRINITY_REWRITING_PLAY_BODY_LHS: &str = "trinity.rewriting.play.lhs";
pub const TRINITY_REWRITING_PLAY_BODY_RHS: &str = "trinity.rewriting.play.rhs";
pub const TRINITY_REWRITING_PLAY_BODY_JACK: &str = "trinity.rewriting.play.jack";
pub const TRINITY_REWRITING_PLAY_BODY_EXPRESSION: &str = "trinity.rewriting.play.expression";
pub const TRINITY_REWRITING_PLAY_BODY_PARAMETERS: &str = "trinity.rewriting.play.parameters";
pub const TRINITY_REWRITING_PLAY_BODY_ARTIFACT: &str = "trinity.rewriting.play.artifact";
pub const TRINITY_REWRITING_PLAY_BODY_CATALOGUE: &str = "trinity.rewriting.play.catalogue";
pub const TRINITY_REWRITING_PLAY_BODY_INSPECTION: &str = "trinity.rewriting.play.inspection";
pub const TRINITY_REWRITING_PLAY_WINDOW_BEFORE: &str = "trinity-rewriting-before";
pub const TRINITY_REWRITING_PLAY_WINDOW_AFTER: &str = "trinity-rewriting-after";
pub const TRINITY_REWRITING_PLAY_WINDOW_LHS: &str = "trinity-rewriting-lhs";
pub const TRINITY_REWRITING_PLAY_WINDOW_RHS: &str = "trinity-rewriting-rhs";
pub const TRINITY_REWRITING_PLAY_WINDOW_JACK: &str = "trinity-rewriting-jack";
pub const TRINITY_REWRITING_PLAY_WINDOW_EXPRESSION: &str = "trinity-rewriting-expression";
pub const TRINITY_REWRITING_PLAY_WINDOW_PARAMETERS: &str = "trinity-rewriting-parameters";
pub const TRINITY_REWRITING_PLAY_RULE_NAME: &str = "label-core";


/// ⏯️ The tool id of the preview run.
pub const TRINITY_REWRITING_PREVIEW_TOOL: &str = "rewritePreview";
pub const TRINITY_LOD_MODE_AUTOMATIC: &str = "automatic";
/// 🕹️ The interaction domain of rule variables.
pub const RULE_DOMAIN: &str = "rule";
/// 🕹️ The interaction domain of working graph ids.
pub const GRAPH_DOMAIN: &str = "graph";
/// 🎯️ How a canvas names a picked node, edge and port in both interaction domains.
pub const NODE_TARGET_PREFIX: &str = "rewriting.node.";
pub const EDGE_TARGET_PREFIX: &str = "rewriting.edge.";
pub const PORT_TARGET_PREFIX: &str = "rewriting.port.";

/// 🔎️ The document id behind a picked target; a port stands for its node and any other text names itself.
pub fn element_of_target(target: &str) -> &str {
    if let Some(port) = target.strip_prefix(PORT_TARGET_PREFIX) {
        return port.rsplit_once('@').map_or(port, |(node, _)| node);
    }
    target.strip_prefix(NODE_TARGET_PREFIX).or_else(|| target.strip_prefix(EDGE_TARGET_PREFIX)).unwrap_or(target)
}

/// 🧺️ The document ids behind picked targets, each once and in pick order.
pub fn elements_of_targets(targets: &[String]) -> Vec<String> {
    let mut elements: Vec<String> = Vec::with_capacity(targets.len());
    for element in targets.iter().map(|target| element_of_target(target)) {
        if !elements.iter().any(|known| known == element) {
            elements.push(element.to_owned());
        }
    }
    elements
}
//#endregion 🔖️Constants
