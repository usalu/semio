//! 🧰️ Which tools take which options, and which type of the library a tool draws with: the choice made in the options rail while it still exists in the model, else the type selected in the
//! library, else the first of its family.

use crate::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;

/// 🧱️ The family of the library a tool draws its type from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Wall,
    CurtainWall,
    Column,
    Beam,
    Slab,
    Ceiling,
    Roof,
    Window,
    Door,
    Component,
}

impl Family {
    /// 🏷️ The entity kind of the family, the one `createEntity` brings.
    pub fn kind(self) -> &'static str {
        match self {
            Self::Wall => "wall-type",
            Self::CurtainWall => "curtain-wall-type",
            Self::Column => "column-type",
            Self::Beam => "beam-type",
            Self::Slab => "slab-type",
            Self::Ceiling => "ceiling-type",
            Self::Roof => "roof-type",
            Self::Window => "window-type",
            Self::Door => "door-type",
            Self::Component => "family",
        }
    }

    /// 📚️ The types of the family as id and name, in the order the tools fall back through.
    pub fn types(self, snapshot: &ModelSnapshot) -> Vec<(String, String)> {
        macro_rules! named {
            ($rows:expr) => {
                $rows.iter().map(|(id, row)| (id.clone(), row.name.clone())).collect()
            };
        }
        match self {
            Self::Wall => named!(snapshot.wall_types),
            Self::CurtainWall => named!(snapshot.curtain_wall_types),
            Self::Column => named!(snapshot.column_types),
            Self::Beam => named!(snapshot.beam_types),
            Self::Slab => named!(snapshot.slab_types),
            Self::Ceiling => named!(snapshot.ceiling_types),
            Self::Roof => named!(snapshot.roof_types),
            Self::Window => named!(snapshot.window_types),
            Self::Door => named!(snapshot.door_types),
            Self::Component => named!(snapshot.families),
        }
    }
}

/// 🎛️ The options of one tool group: its family of types and whether it draws with a location line and a height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolGroup {
    pub id: &'static str,
    pub family: Family,
    pub wall_shape: bool,
}

/// 🗂️ The option group of a utility; `None` for a tool without options.
pub fn group_of(utility: &str) -> Option<ToolGroup> {
    let (id, family) = match utility {
        "wall" | "wall-arc" => ("wall", Family::Wall),
        "curtain-wall" => ("curtain-wall", Family::CurtainWall),
        "column" | "column-tilt" => ("column", Family::Column),
        "beam" | "beam-arc" => ("beam", Family::Beam),
        "slab" | "slab-walls" => ("slab", Family::Slab),
        "ceiling" | "ceiling-space" => ("ceiling", Family::Ceiling),
        "roof" => ("roof", Family::Roof),
        "window" => ("window", Family::Window),
        "door" => ("door", Family::Door),
        "component" => ("component", Family::Component),
        _ => return None,
    };
    Some(ToolGroup { id, family, wall_shape: id == "wall" })
}

/// 🔎️ The stored value of `option` of the group, from the `tool.option` entries of the config.
pub fn chosen<'a>(entries: &'a [(String, String)], group: &str, option: &str) -> Option<&'a str> {
    entries.iter().find(|(key, _)| key.split_once('.') == Some((group, option))).map(|(_, value)| value.as_str()).filter(|value| !value.is_empty())
}

/// ✅️ The type a tool of `group` draws with: the chosen one while the model has it, else the first selected library entry of the family, else the first of the family.
pub fn in_use(types: &[(String, String)], entries: &[(String, String)], group: ToolGroup, selected: &[String]) -> Option<(String, String)> {
    chosen(entries, group.id, "type").into_iter().chain(selected.iter().map(String::as_str)).find_map(|id| types.iter().find(|(kind, _)| kind == id)).or_else(|| types.first()).cloned()
}

/// 📚️ The library the tools read: the chosen type of the armed tool before the selected entries, so that the first entry of a family wins.
pub fn library(ctx: &BimDispatchCtx<'_>) -> Vec<String> {
    let stored = group_of(&ctx.utility).and_then(|group| chosen(&ctx.tool_options, group.id, "type"));
    stored.into_iter().map(str::to_string).chain(ctx.library_selected.iter().cloned()).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
