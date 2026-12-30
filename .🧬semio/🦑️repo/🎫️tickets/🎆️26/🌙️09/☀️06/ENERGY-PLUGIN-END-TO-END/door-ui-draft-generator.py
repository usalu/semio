from pathlib import Path
from difflib import unified_diff

root = Path.cwd()
editor = Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
model = editor / "🎭️modes/✏️edit/🪟️windows/🧊️model"
ticket = Path(__file__).parent
patch = []

def edit(path, replacements):
    old = (root / path).read_text()
    new = old
    for a, b in replacements:
        count = new.count(a)
        if count != 1:
            raise ValueError(f"{path}: expected one anchor, found {count}: {a!r}")
        new = new.replace(a, b, 1)
    patch.extend(unified_diff(old.splitlines(keepends=True), new.splitlines(keepends=True), fromfile="a/"+str(path), tofile="b/"+str(path)))

session = model / "🧵️gestures/🖱️session/🦀️.rs"
edit(session, [
 ("use super::plan::{self, Targets};", "use super::plan::{self, Targets};\nuse super::doors;"),
 ("    DrawWindow,\n}", "    DrawWindow,\n    DrawDoor,\n}"),
 ("Some(DRAW_WINDOW_UTILITY) => Self::DrawWindow, _ =>", "Some(DRAW_WINDOW_UTILITY) => Self::DrawWindow, Some(doors::DRAW_DOOR_UTILITY) => Self::DrawDoor, _ =>"),
 ("Self::DrawWindow => DRAW_WINDOW_UTILITY }", "Self::DrawWindow => DRAW_WINDOW_UTILITY, Self::DrawDoor => doors::DRAW_DOOR_UTILITY }"),
 ("        \"window\" => Some(plan::window_between(building, state.target, from, to, locale)),", "        \"window\" => Some(plan::window_between(building, state.target, from, to, locale)),\n        \"door\" => Some(doors::door_between(building, state.target, from, to, locale)),"),
 ("        Tool::DrawWindow => {\n            let Some(wall)", """        Tool::DrawDoor => {
            let Some(wall) = upright_selection(building, selection) else { return stay(idle(&next, tool)) };
            let at = if pointer.free { pointer.at } else { snap_window(building, wall, pointer.at, reach) };
            next.cursor = at.to_vec();
            match phase {
                Phase::Down => {
                    next.problem.clear();
                    (next.held, next.grab, next.target) = (true, "door".to_string(), wall);
                    next.points = at.to_vec();
                    stay(next)
                }
                Phase::Move => stay(next),
                Phase::Up => {
                    if !next.held || next.target != wall { return stay(idle(&next, tool)); }
                    let Some(from) = points(&next).first().copied() else { return stay(idle(&next, tool)) };
                    let result = if geometry::distance(from, at) <= reach {
                        doors::door_click(building, wall, at, locale)
                    } else {
                        doors::door_between(building, wall, from, at, locale)
                    };
                    finished(&next, tool, result)
                }
            }
        }
        Tool::DrawWindow => {
            let Some(wall)"""),
 ("        Tool::DrawWindow => match upright_selection", "        Tool::DrawWindow | Tool::DrawDoor => match upright_selection"),
 ("        Tool::DrawWindow | Tool::Select => {", "        Tool::DrawWindow | Tool::DrawDoor | Tool::Select => {"),
 ("            let (true, Some(from), Some(at)) = (state.held, placed.first().copied(), cursor(&state)) else { return preview };", """            if tool == Tool::DrawDoor && !state.held {
                if let (Some(wall), Some(at)) = (upright_selection(building, selection), cursor(&state)) {
                    match doors::door_click(building, wall, at, locale) {
                        Ok(after) => changes(&mut preview.marks, building, &after),
                        Err(refusal) => { preview.refusal = Some(refusal); preview.marks.push(Mark::Point { at, bad: true }); }
                    }
                }
                return preview;
            }
            let (true, Some(from), Some(at)) = (state.held, placed.first().copied(), cursor(&state)) else { return preview };"""),
 ("                        (\"window\", Ok((frame, _, _))) => {", "                        (\"window\" | \"door\", Ok((frame, _, _))) => {"),
 ("        Tool::DrawWindow if upright_selection", """        Tool::DrawDoor if upright_selection(building, selection).is_some() => ("Click the selected wall for a door, or drag its outline. Escape cancels.", "Für eine Tür auf die ausgewählte Wand klicken oder ihren Umriss aufziehen. Escape bricht ab."),
        Tool::DrawDoor => ("Select a wall, then click or drag a door on it.", "Eine Wand auswählen und dann eine Tür darauf klicken oder aufziehen."),
        Tool::DrawWindow if upright_selection"""),
])
edit(model / "🧵️gestures/🦀️.rs", [("pub mod plan;", "pub mod plan;\n#[path = \"🚪️doors/🦀️.rs\"]\npub mod doors;")])
edit(model / "🪛️utilities/🦀️.rs", [("use crate::gestures::session::{", "use crate::gestures::doors::DRAW_DOOR_UTILITY;\nuse crate::gestures::session::{"), ("(DRAW_WINDOW_UTILITY, \"Draw window\", \"Fenster zeichnen\", \"app-window\", \"w\"),", "(DRAW_WINDOW_UTILITY, \"Draw window\", \"Fenster zeichnen\", \"app-window\", \"w\"),\n        (DRAW_DOOR_UTILITY, \"Draw door\", \"Tür zeichnen\", \"door-open\", \"d\"),")])
edit(editor / "🎮️commands/🦀️.rs", [
 ("pub const ADD_WINDOW_ACTION_ID: &str = \"add-window\";", "pub const ADD_WINDOW_ACTION_ID: &str = \"add-window\";\n/// 🚪️ The typed door command.\npub const ADD_DOOR_ACTION_ID: &str = \"add-door\";"),
 ("    SET_RESULT_PERIOD_ACTION_ID,\n];", "    SET_RESULT_PERIOD_ACTION_ID,\n    ADD_DOOR_ACTION_ID,\n];"),
 ("    STACK_STOREYS_ACTION_ID,\n];\npub const ENERGY_MODEL_NATIVE_DESCRIPTORS", "    STACK_STOREYS_ACTION_ID,\n    ADD_DOOR_ACTION_ID,\n];\npub const ENERGY_MODEL_NATIVE_DESCRIPTORS"),
 ("    SetResultPeriod { period: u32 },\n}", "    SetResultPeriod { period: u32 },\n    /// 🚪️ A door on an explicitly identified wall.\n    #[dsl(key = \"add-door\")]\n    AddDoor { surface: u32, width: f64, height: f64, sill: f64, offset: Option<f64> },\n}"),
 ("            Self::AddWindow { .. } => ADD_WINDOW_ACTION_ID,", "            Self::AddWindow { .. } => ADD_WINDOW_ACTION_ID,\n            Self::AddDoor { .. } => ADD_DOOR_ACTION_ID,"),
 ("        super::ADD_WINDOW_ACTION_ID => Command::AddWindow", "        super::ADD_DOOR_ACTION_ID => Command::AddDoor { surface: u32_or(\"surface\", 0), width: f64_or(\"width\", 0.0), height: f64_or(\"height\", 0.0), sill: f64_or(\"sill\", 0.0), offset: number(args, \"offset\") },\n        super::ADD_WINDOW_ACTION_ID => Command::AddWindow"),
])
edit(editor / "🟦️.ts", [("  \"set-result-period\",\n] as const;", "  \"set-result-period\",\n  \"add-door\",\n] as const;")])
edit(model / "🎬️actions/🦀️.rs", [
 ("pub use crate::editor_commands::{ADD_WINDOW_ACTION_ID,", "pub use crate::editor_commands::{ADD_DOOR_ACTION_ID, ADD_WINDOW_ACTION_ID,"),
 ("        command(\n            SET_WINDOW_RATIO_ACTION_ID,", """        command(
            ADD_DOOR_ACTION_ID,
            "Add door by values",
            "Tür nach Werten hinzufügen",
            "Adds a door using the wall's authored construction. Without an offset it is centred.",
            "Fügt eine Tür mit der vorhandenen Konstruktion der Wand hinzu. Ohne Abstand wird sie zentriert.",
            vec![number("surface", "Wall id", "Wand-ID").required(), number("width", "Width (m)", "Breite (m)").required(), number("height", "Height (m)", "Höhe (m)").required(), number("sill", "Threshold height (m)", "Schwellenhöhe (m)"), number("offset", "Offset from the left (m)", "Abstand von links (m)")],
        ),
        command(
            SET_WINDOW_RATIO_ACTION_ID,"""),
])
edit(editor / "🧵️gesture-reduce/🦀️.rs", [
 ("use super::model_window::gestures::plan::{self, Targets};", "use super::model_window::gestures::plan::{self, Targets};\nuse super::model_window::gestures::doors;"),
 ("            | Command::AddWindow { .. }", "            | Command::AddWindow { .. }\n            | Command::AddDoor { .. }"),
 ("        Command::SetWindowRatio { surface, ratio, sill } =>", """        Command::AddDoor { surface, width, height, sill, offset } => {
            if *surface == 0 { return Err(refuse(Refusal::NoWall)); }
            let wall = *walls(before, *surface, &[]).first().ok_or_else(|| refuse(Refusal::NoWall))?;
            doors::door_at(before, wall, *width, *height, *sill, *offset, locale).map_err(refuse)?
        }
        Command::SetWindowRatio { surface, ratio, sill } =>"""),
])
edit(editor / "🧮️reduce-and-helpers/🦀️.rs", [("| EnergyModelEditorCommand::AddWindow { .. } |", "| EnergyModelEditorCommand::AddWindow { .. } | EnergyModelEditorCommand::AddDoor { .. } |")])

(ticket / "door-ui-draft.patch").write_text("".join(patch))
