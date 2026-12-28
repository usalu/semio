use semio_ui_declaration::layout::WindowEngagementPossible;

/// 🧭 A keyboard choice belongs to the draft that produced it, independent of row order.
#[derive(Clone, Debug)]
pub struct SearchChoice {
    draft: String,
    id: String,
}

impl SearchChoice {
    pub fn new(draft: &str, id: &str) -> Self {
        Self { draft: draft.into(), id: id.into() }
    }

    pub fn index<'a>(&self, draft: &str, mut rows: impl Iterator<Item = &'a WindowEngagementPossible>) -> Option<usize> {
        if self.draft != draft { return None; }
        rows.position(|row| row.id == self.id)
    }
}

fn command_row(row: &WindowEngagementPossible) -> bool {
    row.id.starts_with("command.") || row.action.as_ref().is_some_and(|action| {
        action.controller_id == "framework" && matches!(action.action.as_str(), "selectSearchTool" | "selectSearchAction")
    })
}

/// 🏷️ Keep localized command names intact while compacting tool options.
pub fn search_row_label(row: &WindowEngagementPossible) -> String {
    if command_row(row) { row.label.clone() }
    else { semio_ui_declaration::layout::engagement_keys::normalize_engagement_action_text(&row.label) }
}

fn folded(text: &str) -> String {
    text.to_lowercase().replace('ä', "ae").replace('ö', "oe").replace('ü', "ue").replace('ß', "ss")
}

fn words(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).collect()
}

fn name_score(query: &[&str], prefix: &str, name: &str) -> u8 {
    if query.is_empty() { return 0; }
    let name = folded(name);
    let terms = words(&name);
    if terms.concat().starts_with(prefix) { 2 }
    else if query.iter().all(|part| terms.iter().any(|term| term.starts_with(*part))) { 1 }
    else { 0 }
}

/// 🔎 Commands match word starts. Engagements also offer partial matches without confirming them.
pub fn filter_search_possibles<'a>(draft: &str, rows: &'a [WindowEngagementPossible]) -> Vec<&'a WindowEngagementPossible> {
    use semio_ui_declaration::layout::engagement_keys::{engagement_number, engagement_rank_score};
    let text = folded(draft.trim());
    let query = words(&text);
    let prefix = query.concat();
    let numeric = engagement_number(draft).is_some();
    let mut ranked = Vec::new();
    let mut named = false;
    for row in rows {
        let command = command_row(row);
        if text.is_empty() {
            ranked.push((if command { 0 } else { 2 }, 0, row));
        } else if command {
            let score = name_score(&query, &prefix, &row.label);
            if score > 0 { ranked.push((if score == 2 { 1 } else { 0 }, i32::from(score), row)); }
        } else if !numeric {
            let score = engagement_rank_score(draft, row);
            if score < 0 && name_score(&query, &prefix, &row.label) == 0 { continue; }
            let direct = [row.label.as_str(), &row.id, row.detail.as_deref().unwrap_or("")].iter().any(|name| folded(name).starts_with(&text));
            named |= direct;
            ranked.push((if direct { 3 } else { 2 }, score, row));
        }
    }
    ranked.sort_by_key(|&(tier, score, _)| std::cmp::Reverse((if !named && tier == 1 { 3 } else { tier }, score)));
    ranked.into_iter().map(|(_, _, row)| row).collect()
}

/// 🎯 A substring can suggest a row. Only a name prefix or an explicit choice confirms it.
pub fn search_confirmed_index(draft: &str, rows: &[WindowEngagementPossible], chosen: Option<usize>, closed_space: bool) -> Option<usize> {
    let index = if let Some(index) = chosen {
        index
    } else if draft.trim().is_empty() {
        0
    } else {
        let query = folded(draft);
        let parts = words(&query);
        let prefix = parts.concat();
        rows.iter().position(|row| {
            [Some(row.label.as_str()), row.detail.as_deref(), row.shortcut.as_deref()].into_iter().flatten().any(|name| name_score(&parts, &prefix, name) > 0)
        })?
    };
    let row = rows.get(index)?;
    (!closed_space || !command_row(row)).then_some(index)
}
