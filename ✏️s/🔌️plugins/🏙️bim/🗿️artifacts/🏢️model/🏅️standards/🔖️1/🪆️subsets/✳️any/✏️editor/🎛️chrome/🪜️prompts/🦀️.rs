//! 🪜️ What to do next with the armed tool: one row per utility with the prompt of every step of its gesture and what the entry field takes at that step, and the gesture keys that act there.

use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;

/// 🗣️ One label of the terminology.
pub type Label = for<'a> fn(&'a BimLabels) -> &'a str;

/// 🪜️ One step of a gesture: what to do and what can be typed.
#[derive(Clone, Copy)]
pub struct Step {
    pub prompt: Label,
    pub hint: Label,
}

macro_rules! step {
    ($prompt:ident) => {
        Step { prompt: |labels| labels.$prompt.as_str(), hint: |labels| labels.entry_placeholder.as_str() }
    };
    ($prompt:ident, $hint:ident) => {
        Step { prompt: |labels| labels.$prompt.as_str(), hint: |labels| labels.$hint.as_str() }
    };
}

macro_rules! prompts {
    ($($($utility:literal)|+ => [$($step:expr),+];)+) => {
        /// 🗂️ The steps of the utilities that share them, in gesture order.
        pub static PROMPTS: &[(&[&str], &[Step])] = &[$((&[$($utility),+], &[$($step),+])),+];
    };
}

prompts! {
    "select" => [step!(step_select)];
    "wall" | "curtain-wall" | "beam" | "grid" => [step!(step_start), step!(step_next)];
    "wall-arc" | "beam-arc" => [step!(step_start), step!(step_end), step!(step_arc)];
    "railing" | "ramp" => [step!(step_start), step!(step_path)];
    "measure" => [step!(step_first_point), step!(step_second_point)];
    "slab" | "roof" | "ceiling" => [step!(step_first_corner), step!(step_corner)];
    "load-area" => [step!(step_first_corner), step!(step_corner)];
    "slab-walls" => [step!(step_wall_loop)];
    "ceiling-space" | "space" => [step!(step_room)];
    "column" | "support" => [step!(step_place)];
    "load-point" => [step!(step_member)];
    "load-line" => [step!(step_member), step!(step_load_end)];
    "stair" => [step!(step_stair), step!(step_direction)];
    "move" => [step!(step_base), step!(step_target, hint_distance)];
    "rotate" => [step!(step_pivot), step!(step_reference), step!(step_angle, hint_angle)];
    "copy" => [step!(step_base), step!(step_copy, hint_distance)];
    "mirror" => [step!(step_axis_start), step!(step_axis_end)];
    "array" => [step!(step_base), step!(step_first_copy, hint_distance), step!(step_count, hint_count)];
    "array-radial" => [step!(step_pivot), step!(step_reference), step!(step_array_step, hint_angle)];
    "offset" => [step!(step_wall), step!(step_side, hint_distance)];
    "trim" | "extend" => [step!(step_cut_target), step!(step_cut_walls)];
    "align" => [step!(step_align)];
    "split" => [step!(step_split), step!(step_split_point)];
    "split-wall" => [step!(step_split_wall)];
    "sweep" => [step!(step_sweep)];
    "column-tilt" => [step!(step_member), step!(step_tilt_top)];
    "curtain-grid" => [step!(step_grid_line)];
    "curtain-cell" => [step!(step_cell)];
    "window" | "door" | "opening" => [step!(step_wall)];
    "component" => [step!(step_component, hint_component)];
    "route" => [step!(step_route, hint_route)];
    "dimension" => [step!(step_dimension), step!(step_dimension_line)];
    "tag" => [step!(step_tag)];
    "text-note" => [step!(step_note)];
    "leader" => [step!(step_leader), step!(step_leader_text)];
    "viewport" => [step!(step_viewport)];
    "draw-section" | "draw-elevation" => [step!(step_view_start), step!(step_view_end), step!(step_view_depth)];
    "paste" => [step!(step_paste)];
}

/// 🔎️ The step of `utility` at `stage`; a stage past the last keeps the last.
pub fn step_of(utility: &str, stage: u8) -> Option<Step> {
    let (_, steps) = PROMPTS.iter().find(|(utilities, _)| utilities.contains(&utility))?;
    steps.get(usize::from(stage)).or_else(|| steps.last()).copied()
}

/// 🎹️ The gesture keys that act for `utility` at `stage`, as the next-step line names them: the choice keys a tool answers to at any time, then, once a gesture runs, the next value,
/// the step back and the cancel.
pub fn keys_of(utility: &str, stage: u8) -> Vec<Label> {
    let running = stage > 0;
    let mut keys: Vec<Label> = match utility {
        "component" => vec![|labels| labels.key_tab_type.as_str(), |labels| labels.key_space_flip.as_str()],
        "route" => vec![|labels| labels.key_tab_option.as_str()],
        "window" | "door" | "opening" => vec![|labels| labels.key_tab_end.as_str(), |labels| labels.key_space_flip.as_str()],
        "wall" | "wall-arc" => vec![|labels| labels.key_space_location.as_str()],
        "draw-section" | "draw-elevation" if running => vec![|labels| labels.key_space_direction.as_str()],
        _ => Vec::new(),
    };
    if running {
        if !matches!(utility, "component" | "route" | "window" | "door" | "opening" | "select" | "draw-section" | "draw-elevation" | "rotate" | "copy" | "mirror" | "array" | "array-radial") {
            keys.insert(0, |labels| labels.key_tab_value.as_str());
        }
        keys.push(|labels| labels.key_back.as_str());
        keys.push(|labels| labels.key_cancel.as_str());
    }
    keys
}

/// ⌨️ A keybinding as it is shown: `shift+u` reads `Shift+U`.
pub fn shortcut(keys: &str) -> String {
    keys.split('+')
        .map(|part| {
            let mut letters = part.chars();
            letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
        })
        .collect::<Vec<_>>()
        .join("+")
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
