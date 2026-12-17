//! 🎯️ Boundary target ordinals and display choices shared by both FEM editors.

/// 🎯️ Lists selectable boundary ordinals in mesh order, with cap faces first for extrusions.
pub fn boundary_target_options(
    caps: &[&str],
    outline_len: usize,
    opening_lens: impl IntoIterator<Item = usize>,
    [outline_label, opening_label, side_label]: [&str; 3],
) -> Vec<(String, String)> {
    let labels = caps.iter().map(|name| (*name).to_owned()).chain(
        std::iter::once(outline_len).chain(opening_lens).enumerate().flat_map(|(ring, len)| {
            let name = if ring == 0 { outline_label.to_owned() } else { format!("{opening_label} {ring}") };
            (1..=len).map(move |side| format!("{name} · {side_label} {side}"))
        }),
    );
    labels.enumerate().map(|(index, label)| (index.to_string(), label)).collect()
}
