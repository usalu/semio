"""📮️ Turn 11, after turn 7: the Claims window and the gateway show claims the claim store has not confirmed.

Usage / Aufruf: python3 -B claims.py [--check | --apply | --overlay DIR]"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "go-removal"))
from patch import MODULES, Patch

patch = Patch()
D = MODULES + "🎛️dashboard/"
PLANE = D + "🖥️terminal/🗂️plane/🦀️.rs"
READ = D + "🖥️terminal/🗂️plane/📥️read/🦀️.rs"
patch.read("🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/📮️deferred/🦀️.rs")

patch.edit(READ, "use semio_framework_filesystem_folder_watch::{Accept, Subject, Watch};\n", "use semio_framework_filesystem_folder_watch::{Accept, Subject, Watch};\n\npub use file_claims::deferred::Claim as Unconfirmed;\n")
patch.edit(READ, "    pub conflicts: Vec<Conflict>,\n    pub skipped", "    pub conflicts: Vec<Conflict>,\n    pub unconfirmed: Vec<Unconfirmed>,\n    pub skipped")
patch.edit(READ, "    Ok(Claims { rows, conflicts, skipped, at_ms })", """    let mut unconfirmed = file_claims::deferred::read(&file_claims::deferred::journal(root, &environment), at_ms);
    unconfirmed.retain(|claim| claim.refused.is_none() || !state.conflicts.iter().any(|value| value["agent"] == claim.agent.as_str() && value["path"] == claim.path.as_str()));
    Ok(Claims { rows, conflicts, unconfirmed, skipped, at_ms })""")
patch.edit(READ, "        Domain::Claims => file_claims::Directories::resolve(root, &environment).watched().into_iter().map(|(path, depth)| Subject { path, depth }).collect(),",
           "        Domain::Claims => file_claims::Directories::resolve(root, &environment).watched().into_iter().chain([(file_claims::deferred::journal(root, &environment), 0)]).map(|(path, depth)| Subject { path, depth }).collect(),")

patch.edit(PLANE, "pub use read::{AgentRow, ClaimRow, Claims, Conflict, Domain, Work};", "pub use read::{AgentRow, ClaimRow, Claims, Conflict, Domain, Unconfirmed, Work};")
patch.edit(D + "🖥️terminal/🦀️.rs", "plane::{AgentRow, ClaimRow, Claims, ClaimsView, Conflict, ", "plane::{AgentRow, ClaimRow, Claims, ClaimsView, Conflict, Unconfirmed, ")
patch.edit(PLANE, "                if !claims.conflicts.is_empty() {\n", """                let waiting: Vec<&Unconfirmed> = claims.unconfirmed.iter().filter(|claim| filter.matches(&[&claim.path, &claim.agent, claim.ticket.as_deref().unwrap_or_default(), claim.note.as_deref().unwrap_or_default()])).collect();
                if !waiting.is_empty() {
                    rows.push((text.plane_unconfirmed_head.fill(&[("count", &waiting.len().to_string())]).into_string(), RowAction::None));
                    for claim in waiting {
                        let row = match &claim.refused {
                            Some((holder, held)) => (text.plane_conflict.fill(&[("agent", &claim.agent), ("path", &claim.path), ("holder", holder), ("held", held)]).into_string(), RowAction::None),
                            None => {
                                let detail: String = [&claim.ticket, &claim.note].into_iter().flatten().map(|value| format!("  {value}")).collect();
                                (text.plane_unconfirmed.fill(&[("path", &claim.path), ("agent", &claim.agent), ("age", &age(claims.at_ms.saturating_sub(claim.since), text))]).into_string() + &detail, RowAction::Claim(claim.agent.clone(), claim.path.clone()))
                            }
                        };
                        rows.push(row);
                    }
                }
                if !claims.conflicts.is_empty() {
""")
patch.edit(PLANE, "                let ticket = self.plane.claims().and_then(|claims| claims.rows.iter().find(|claim| claim.agent == agent && claim.path == path)).and_then(|claim| claim.ticket.clone());",
           """                let ticket = self.plane.claims().and_then(|claims| {
                    let held = claims.rows.iter().find(|claim| claim.agent == agent && claim.path == path).map(|claim| claim.ticket.clone());
                    held.or_else(|| claims.unconfirmed.iter().find(|claim| claim.agent == agent && claim.path == path).map(|claim| claim.ticket.clone())).flatten()
                });""")
patch.edit(D + "🖥️terminal/🌐️labels/🦀️.rs", "    plane_conflicts_head: ", """    plane_unconfirmed_head: "Not confirmed by the claim store: {count}", "Vom Beanspruchungsspeicher nicht bestätigt: {count}";
    plane_unconfirmed: "{path}  {agent}  waiting {age}", "{path}  {agent}  wartet {age}";
    plane_conflicts_head: """)

GATEWAY = D + "🎛️console/🛂️gateway/"
RUST = GATEWAY + "🗂️plane/🦀️.rs"
patch.edit(RUST, "fn claims(root: &Path, language: &str, problems: &mut Vec<String>) -> (Vec<Value>, Vec<Value>) {", "fn claims(root: &Path, language: &str, problems: &mut Vec<String>) -> (Vec<Value>, Vec<Value>, Vec<Value>) {")
patch.edit(RUST, "    (rows, holders.into_iter().map(|(path, holders)| json!({\"path\": path, \"holders\": holders})).collect())", """    let unconfirmed = claims.unconfirmed.iter().map(|claim| {
        let (holder, held) = claim.refused.clone().unzip();
        json!({"agent": claim.agent, "path": claim.path, "sinceMs": claim.since, "atMs": claim.at, "ticket": claim.ticket, "note": claim.note, "heldBy": holder, "heldPath": held})
    }).collect();
    (rows, holders.into_iter().map(|(path, holders)| json!({"path": path, "holders": holders})).collect(), unconfirmed)""")
patch.edit(RUST, "    let (claims, conflicts) = claims(", "    let (claims, conflicts, unconfirmed) = claims(")
patch.edit(RUST, '"conflicts": conflicts, "agents"', '"conflicts": conflicts, "unconfirmed": unconfirmed, "agents"')

contract = GATEWAY + "contract.json"
text = {"type": "string"}
time = {"type": "integer", "minimum": 0}
optional = {"type": ["string", "null"]}
row = {"type": "object", "properties": {"agent": text, "path": text, "sinceMs": time, "atMs": time, "ticket": optional, "note": optional, "heldBy": optional, "heldPath": optional},
       "required": ["agent", "path", "sinceMs", "atMs"], "additionalProperties": False}
block = json.dumps({"unconfirmed": {"type": "array", "items": row}}, ensure_ascii=False, indent=1)[2:-2]
patch.edit(contract, '    "conflicts": {\n     "type": "array",', "\n".join("   " + line for line in block.split("\n")) + ',\n    "conflicts": {\n     "type": "array",')
patch.edit(contract, '    "conflicts",\n    "agents",', '    "conflicts",\n    "unconfirmed",\n    "agents",')
patch.edit(D + "📱️mobile/tests/gateway.json", '"holders":["sample-agent","other-agent"]}],\n', '"holders":["sample-agent","other-agent"]}],\n    "unconfirmed": [{"agent":"sample-agent","path":"samples/draft.md","sinceMs":1735085990000,"atMs":1735085990000,"ticket":null,"note":"editing","heldBy":null,"heldPath":null}],\n')

FIXTURE = D + "🧪️tests/🧫️fixtures/🗂️plane/🔣️.json"
UNIT = D + "🖥️terminal/🧪️tests/🔬️unit/🗂️plane/🦀️.rs"
patch.edit(FIXTURE, '  "agents": [\n', """  "unconfirmed": [
    { "path": "src/new.rs", "agent": "gamma", "sinceMs": 5000, "atMs": 6000, "ticket": "26/12/04/SHIP-CORE", "note": "while the store was away" },
    { "path": "docs/api.md", "agent": "gamma", "sinceMs": 4000, "atMs": 7000, "heldBy": "beta", "heldPath": "docs/" }
  ],
  "agents": [
""")
patch.edit(FIXTURE, '  "rows": {\n', """  "rows": {
    "claims-unconfirmed": {
      "en": [
        "Not confirmed by the claim store: 2",
        "src/new.rs  gamma  waiting 5 s  26/12/04/SHIP-CORE  while the store was away",
        "gamma wanted docs/api.md, held by beta at docs/"
      ],
      "de": [
        "Vom Beanspruchungsspeicher nicht bestätigt: 2",
        "src/new.rs  gamma  wartet 5 s  26/12/04/SHIP-CORE  while the store was away",
        "gamma wollte docs/api.md, gehalten von beta bei docs/"
      ]
    },
""")
patch.edit(UNIT, "Claims, Conflict, RowAction, Work};", "Claims, Conflict, RowAction, Unconfirmed, Work};")
patch.edit(UNIT, "            skipped: None, at_ms:", "            unconfirmed: Vec::new(), skipped: None, at_ms:")
patch.edit(UNIT, "    #[test]\n    fn claims_list_who_edits_what_and_the_refused_ones() {", """    #[test]
    fn unconfirmed_claims_render_the_shared_rows_in_both_languages() {
        let data = data();
        let optional = |row: &serde_json::Value, key: &str| row[key].as_str().map(str::to_string);
        let unconfirmed: Vec<Unconfirmed> = data["unconfirmed"].as_array().unwrap().iter().map(|row| Unconfirmed { agent: text(row, "agent").into(), path: text(row, "path").into(), since: row["sinceMs"].as_u64().unwrap(), at: row["atMs"].as_u64().unwrap(), ticket: optional(row, "ticket"), note: optional(row, "note"), refused: optional(row, "heldBy").zip(optional(row, "heldPath")) }).collect();
        for language in ["en", "de"] {
            let (mut dashboard, mut tui, index) = fed(language, Action::ShowClaims);
            dashboard.feed_claims(&mut tui, Claims { unconfirmed: unconfirmed.clone(), ..claims() });
            dashboard.frame(&mut tui);
            let shown = rows(&dashboard, index);
            let expected: Vec<&str> = data["rows"]["claims-unconfirmed"][language].as_array().unwrap().iter().map(|row| row.as_str().unwrap()).collect();
            let start = shown.iter().position(|row| row == expected[0]).unwrap_or_else(|| panic!("{shown:?}"));
            assert_eq!(shown[start..start + expected.len()], expected[..], "{language}");
        }
    }

    #[test]
    fn claims_list_who_edits_what_and_the_refused_ones() {""")
oracle = D + "🧪️tests/🧫️fixtures/🗂️plane/🐍️.py"
patch.changed[oracle] = (Path(__file__).resolve().parent / "claims-oracle.py").read_text(encoding="utf8")
patch.finish()
