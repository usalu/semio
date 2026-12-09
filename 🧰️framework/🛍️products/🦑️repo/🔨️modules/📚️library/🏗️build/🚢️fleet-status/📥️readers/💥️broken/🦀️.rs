//! 💥️ The broken crates of the fleet: the boards every sweeping machine publishes in the fleet store, merged to the freshest check per crate, as ordered facts.
//!
//! @see ../../../💥️broken/🟦️.ts `brokenSectionV1`

use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use std::path::PathBuf;

use crate::native::broken as owner;

fn utf16(left: &str, right: &str) -> std::cmp::Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

fn seconds(now: u64, past: f64) -> u64 { (now as f64 - past + 500.0).floor().max(0.0) as u64 / 1000 }

fn replaces(known: &Json, row: &Json) -> bool {
    row.at("status").text() != "unchecked" && (known.at("status").text() == "unchecked" || row.at("checkedAtMs").num() > known.at("checkedAtMs").num())
}

/// 🔀️ Merges boards into the section: the freshest known check per crate, worst first, with the origins and the counts.
pub fn section(boards: &[Json], now: u64) -> Option<Json> {
    if boards.is_empty() { return None; }
    let mut best: Vec<(String, Json)> = Vec::new();
    for board in boards {
        for row in board.at("rows").list() {
            let name = row.at("crate").text().to_owned();
            let mut chosen = row.clone();
            if !row.has("origin") { chosen.set("origin", board.at("origin").clone()); }
            match best.iter_mut().find(|(known, _)| *known == name) {
                None => best.push((name, chosen)),
                Some(slot) => if replaces(&slot.1, row) { slot.1 = chosen; },
            }
        }
    }
    let rank = |row: &Json| ["broken", "blocked", "unchecked", "ok"].iter().position(|status| *status == row.at("status").text()).unwrap_or(4);
    let mut counts = [("ok", 0u64), ("broken", 0), ("blocked", 0), ("unchecked", 0)];
    for (_, row) in &best { if let Some(slot) = counts.iter_mut().find(|(status, _)| *status == row.at("status").text()) { slot.1 += 1; } }
    let mut rows: Vec<Json> = best.into_iter().map(|(_, row)| row).collect();
    rows.sort_by(|left, right| rank(left).cmp(&rank(right)).then_with(|| utf16(left.at("crate").text(), right.at("crate").text())));
    rows.truncate(owner::RULES["limits"]["maximumRows"].as_u64().unwrap_or(0) as usize);
    let mut origins: Vec<Json> = boards.iter().map(|board| Json::obj().with("origin", board.at("origin").clone()).with("ageSeconds", Json::from(seconds(now, board.at("atMs").num()))).with("crates", Json::from(board.at("rows").list().len()))).collect();
    origins.sort_by(|left, right| utf16(left.at("origin").text(), right.at("origin").text()));
    let mut tally = Json::obj();
    for (status, count) in counts { tally.set(status, Json::from(count)); }
    Some(Json::obj().with("atMs", Json::from(now)).with("origins", Json::Arr(origins)).with("counts", tally).with("rows", Json::Arr(rows)))
}

/// 📥️ The `broken` fact of the fleet store; nothing when no machine publishes a board.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let Some(store) = ctx.store()? else { return Ok(Json::obj()) };
    let mut directory: PathBuf = store;
    for word in owner::RULES["store"]["directory"].as_array().into_iter().flatten().filter_map(|word| word.as_str()) { directory.push(word); }
    let file = owner::RULES["store"]["boardFile"].as_str().unwrap_or("broken.json");
    let mut names: Vec<PathBuf> = std::fs::read_dir(&directory).into_iter().flatten().filter_map(Result::ok).map(|entry| entry.path()).collect();
    names.sort_by(|left, right| utf16(&left.to_string_lossy(), &right.to_string_lossy()));
    let mut boards: Vec<Json> = Vec::new();
    for path in names {
        if ctx.cancelled() { break; }
        if let Some(record) = owner::read_board_text(&path.join(file)).and_then(|text| Json::parse(&text)) {
            boards.push(record);
            if let Some(partial) = section(&boards, ctx.now) { ctx.publish(Json::obj().with("broken", partial)); }
        }
    }
    if ctx.cancelled() { return Err(ctx.timeout()); }
    Ok(section(&boards, ctx.now).map_or_else(Json::obj, |found| Json::obj().with("broken", found)))
}

/// 🧾️ The text lines of the section as `repo fleet status --detail` shows them.
pub fn lines(section: &Json, language: &str, rows: usize) -> Vec<String> {
    let value: serde_json::Value = serde_json::from_str(&section.compact()).unwrap_or(serde_json::Value::Null);
    owner::render(&value, language, rows).lines().map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_section_equals_the_typescript_twin() {
        let fixture = Json::parse(include_str!("../🧪️tests/🧫️fixtures/group-d.json")).expect("fixture");
        let broken = fixture.at("broken");
        let section = section(broken.at("boards").list(), broken.at("now").num() as u64).expect("section");
        assert_eq!(section.pretty(), broken.at("section").pretty());
    }
}
