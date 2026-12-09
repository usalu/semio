//! 🎞️ The scripted interaction of one scenario: the steps of `bim.tool-latency.scenarios/v1` decoded into operations, and the deterministic pointer path of a hover.

use serde_json::Value;

/// 🎬️ What one step does.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Press(String),
    Release(String),
    Click(String),
    Double(String),
    Finish,
    Escape,
    Hover { from: String, to: String, moves: Option<usize> },
    Type(String),
    Submit(String),
}

/// 🎞️ One step: what it does, the utility armed while it runs when it differs from the scenario's, and whether its time counts as a commit.
#[derive(Clone, Debug, PartialEq)]
pub struct Op {
    pub kind: Kind,
    pub utility: Option<String>,
    pub commit: bool,
}

fn text(step: &Value, key: &str) -> Result<String, String> {
    step.get(key).and_then(Value::as_str).map(str::to_string).ok_or_else(|| format!("step {step} needs `{key}`"))
}

/// 🔓️ Decodes the steps of a scenario.
pub fn parse(steps: &[Value]) -> Result<Vec<Op>, String> {
    steps
        .iter()
        .map(|step| {
            let kind = match step.get("op").and_then(Value::as_str).unwrap_or_default() {
                "press" => Kind::Press(text(step, "at")?),
                "release" => Kind::Release(text(step, "at")?),
                "click" => Kind::Click(text(step, "at")?),
                "double" => Kind::Double(text(step, "at")?),
                "finish" => Kind::Finish,
                "escape" => Kind::Escape,
                "hover" => Kind::Hover { from: text(step, "from")?, to: text(step, "to")?, moves: step.get("moves").and_then(Value::as_u64).map(|moves| moves as usize) },
                "type" => Kind::Type(text(step, "value")?),
                "submit" => Kind::Submit(text(step, "value")?),
                other => return Err(format!("unknown op `{other}`")),
            };
            Ok(Op { kind, utility: step.get("utility").and_then(Value::as_str).map(str::to_string), commit: step.get("commit").and_then(Value::as_bool).unwrap_or(false) })
        })
        .collect()
}

/// 🧭️ The anchors a step names.
pub fn anchors_of(op: &Op) -> Vec<&str> {
    match &op.kind {
        Kind::Press(at) | Kind::Release(at) | Kind::Click(at) | Kind::Double(at) => vec![at.as_str()],
        Kind::Hover { from, to, .. } => vec![from.as_str(), to.as_str()],
        _ => Vec::new(),
    }
}

/// 〰️ The pointer path of a hover: `moves` points from `from` to `to`, each displaced across the line by `wobble * sin(2 pi * cycles * t)` so the pointer crosses what lies along the way and never repeats a point.
pub fn path(from: [f64; 2], to: [f64; 2], moves: usize, wobble: f64, cycles: f64) -> Vec<[f64; 2]> {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let length = dx.hypot(dy).max(1e-9);
    let (nx, ny) = (-dy / length, dx / length);
    (1..=moves)
        .map(|index| {
            let t = index as f64 / moves as f64;
            let offset = wobble * (std::f64::consts::TAU * cycles * t).sin();
            [from[0] + dx * t + nx * offset, from[1] + dy * t + ny * offset]
        })
        .collect()
}

/// ⌨️ The prefixes of a typed line, one per keystroke.
pub fn keystrokes(line: &str) -> Vec<String> {
    line.char_indices().map(|(at, character)| line[..at + character.len_utf8()].to_string()).collect()
}
