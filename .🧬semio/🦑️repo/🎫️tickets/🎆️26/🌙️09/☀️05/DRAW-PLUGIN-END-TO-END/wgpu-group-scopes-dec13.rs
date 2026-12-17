/// 🧬 Authored membership itself requests an isolated compositing scope.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CanvasGroup {
    pub id: String,
    pub opacity: f32,
    pub blend_mode: String,
}

/// 🎨 A validated isolated surface, composited once against its parent at close.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasScope {
    pub identity: CanvasScopeIdentity,
    pub opacity: f32,
    pub blend_mode: String,
}

/// 🪪 Distinguishes authored group identities from per-layer surfaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanvasScopeIdentity {
    Group(String),
    Layer(usize),
}

/// 📜 Ordered operations carry layer indices into the same resolved frame.
#[derive(Clone, Debug, PartialEq)]
pub enum CanvasScopeOp {
    Begin(CanvasScope),
    Paint(usize),
    End(CanvasScopeIdentity),
}

/// ⚠️ Rejects the entire plan before the caller emits any packet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanvasScopeError {
    InvalidGroup,
    InvalidLayer,
    InconsistentGroup,
    ReenteredGroup,
    DepthExceeded,
}

fn canvas_scope_blend(mode: &str) -> bool {
    matches!(mode, "normal" | "multiply" | "screen" | "overlay" | "darken" | "lighten" | "color-dodge" | "color-burn" | "hard-light" | "soft-light" | "difference" | "exclusion" | "hue" | "saturation" | "color" | "luminosity")
}

fn canvas_scope_opacity(value: f32) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

/// 🧭 Plans painter-ordered isolated ancestry and node surfaces without mutating a draw list.
pub fn canvas_scope_plan(layers: &[CanvasLayer], max_depth: usize) -> Result<Vec<CanvasScopeOp>, CanvasScopeError> {
    use std::collections::{HashMap, HashSet};
    let mut plan = Vec::new();
    let mut open: Vec<CanvasGroup> = Vec::new();
    let mut seen: HashMap<&str, (&CanvasGroup, Vec<&str>)> = HashMap::new();
    let mut closed = HashSet::new();
    for (index, layer) in layers.iter().enumerate() {
        if layer.role.as_deref() == Some("meta") || layer.visible == Some(false) { continue; }
        let mut path = HashSet::new();
        for (depth, group) in layer.groups.iter().enumerate() {
            if group.id.is_empty() || !path.insert(group.id.as_str()) || !canvas_scope_opacity(group.opacity) || !canvas_scope_blend(&group.blend_mode) {
                return Err(CanvasScopeError::InvalidGroup);
            }
            let parent: Vec<_> = layer.groups[..depth].iter().map(|g| g.id.as_str()).collect();
            if let Some((previous, prior_parent)) = seen.get(group.id.as_str()) {
                if *previous != group || *prior_parent != parent { return Err(CanvasScopeError::InconsistentGroup); }
            } else {
                seen.insert(&group.id, (group, parent));
            }
        }
        let opacity = layer.opacity.unwrap_or(1.0);
        let blend = layer.blend_mode.as_deref().unwrap_or("normal");
        if !canvas_scope_opacity(opacity) || !canvas_scope_blend(blend) { return Err(CanvasScopeError::InvalidLayer); }
        let node_scope = opacity != 1.0 || blend != "normal";
        if layer.groups.len() + usize::from(node_scope) > max_depth { return Err(CanvasScopeError::DepthExceeded); }
        let common = open.iter().zip(&layer.groups).take_while(|(a, b)| a.id == b.id).count();
        for group in open.drain(common..).rev() {
            closed.insert(group.id.clone());
            plan.push(CanvasScopeOp::End(CanvasScopeIdentity::Group(group.id)));
        }
        for group in &layer.groups[common..] {
            if closed.contains(&group.id) { return Err(CanvasScopeError::ReenteredGroup); }
            plan.push(CanvasScopeOp::Begin(CanvasScope { identity: CanvasScopeIdentity::Group(group.id.clone()), opacity: group.opacity, blend_mode: group.blend_mode.clone() }));
            open.push(group.clone());
        }
        let identity = CanvasScopeIdentity::Layer(index);
        if node_scope {
            plan.push(CanvasScopeOp::Begin(CanvasScope { identity: identity.clone(), opacity, blend_mode: blend.to_owned() }));
        }
        plan.push(CanvasScopeOp::Paint(index));
        if node_scope { plan.push(CanvasScopeOp::End(identity)); }
    }
    for group in open.into_iter().rev() { plan.push(CanvasScopeOp::End(CanvasScopeIdentity::Group(group.id))); }
    Ok(plan)
}
