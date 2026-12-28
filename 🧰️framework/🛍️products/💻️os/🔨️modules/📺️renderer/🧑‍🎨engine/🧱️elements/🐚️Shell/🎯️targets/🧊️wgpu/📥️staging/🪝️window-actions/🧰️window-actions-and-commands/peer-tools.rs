/// 🧰 The first idle owner of each declared app tool unavailable in the searching pane.
pub fn window_peer_tools<'a>(
    own: &WindowEngagement,
    tools: &std::collections::BTreeSet<&str>,
    peers: impl IntoIterator<Item = (&'a str, &'a WindowEngagement)>,
) -> Vec<(&'a str, &'a WindowEngagementPossible)> {
    if own.session_active == Some(true) || tools.is_empty() {
        return Vec::new();
    }
    let mut available = tools.clone();
    for row in own.possible_engagements.iter().flatten().filter(|row| row.action.is_some()) {
        available.remove(row.id.as_str());
    }
    let mut offers = Vec::new();
    for (owner, engagement) in peers {
        if available.is_empty() { break; }
        if engagement.session_active == Some(true) { continue; }
        for row in engagement.possible_engagements.iter().flatten() {
            if row.action.is_some() && available.remove(row.id.as_str()) {
                offers.push((owner, row));
            }
        }
    }
    offers
}
