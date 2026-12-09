//! 🗜️ Tree value controls: buttons in a tree row's value column degrade to icon cells before an input shrinks below its minimum, the wgpu twin of React's `resolveTreeValueControls`.
//!
//! Oracle: `🖱️ui/🧪️tests/🧫️fixtures/🗜️tree-value-controls/🔣️.json`, run by `🖱️ui/🧪️tests/🗜️tree-value-controls/🦀️.rs` and by the TypeScript twin beside it.

/// 📏️ Narrowest width a text input in a tree value column keeps before its row is clipped; React's `TREE_VALUE_INPUT_MIN_PX`.
pub const TREE_VALUE_INPUT_MIN: f32 = 48.0;

/// 🔘️ What a control contributes to the value column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TreeValueControl {
    /// ⌨️ A value input that flexes and never keeps less than [`TREE_VALUE_INPUT_MIN`].
    Input,
    /// 🔘️ A button of `caption` px with its caption beside the icon, or `icon` px as the icon cell alone.
    Button { caption: f32, icon: f32 },
}

/// 🧮️ The value column's presentation: whether buttons keep their captions and how wide an input ends up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeValueControlsPresentation {
    pub captions_visible: bool,
    pub input_width: Option<f32>,
}

fn count_and_need(controls: impl Iterator<Item = TreeValueControl>, gap: f32) -> (usize, f32) {
    let (count, sum) = controls.fold((0_usize, 0.0_f32), |(count, sum), control| (count + 1, sum + match control { TreeValueControl::Input => TREE_VALUE_INPUT_MIN, TreeValueControl::Button { caption, .. } => caption }));
    (count, sum + gap * count.saturating_sub(1) as f32)
}

/// 🗜️ Buttons degrade to icon cells when the controls with every caption do not fit `column`; inputs share what the buttons leave, never less than [`TREE_VALUE_INPUT_MIN`].
pub fn resolve_tree_value_controls(column: f32, controls: impl Iterator<Item = TreeValueControl> + Clone, gap: f32, icons_only: bool) -> TreeValueControlsPresentation {
    let has_captions = controls.clone().any(|control| matches!(control, TreeValueControl::Button { caption, icon } if caption > icon));
    let (count, need) = count_and_need(controls.clone(), gap);
    let captions_visible = !icons_only && (!has_captions || need <= column);
    let inputs = controls.clone().filter(|control| matches!(control, TreeValueControl::Input)).count();
    if inputs == 0 {
        return TreeValueControlsPresentation { captions_visible, input_width: None };
    }
    let buttons: f32 = controls.map(|control| match control { TreeValueControl::Button { caption, icon } => if captions_visible { caption } else { icon }, TreeValueControl::Input => 0.0 }).sum();
    let remaining = column - buttons - gap * count.saturating_sub(1) as f32;
    TreeValueControlsPresentation { captions_visible, input_width: Some((remaining / inputs as f32).max(TREE_VALUE_INPUT_MIN)) }
}
