//! ✅️ Model checks: duplicate ids, openings outside or across each other or without a host, overlapping spaces and missing materials.

use super::model::{id_of, outside, overlap, rectangle, shown, walk, Data, Pace, Visit, OPENINGS};
use super::operator::{boolean, growing, number, Arguments, Definition, Outputs, Type, MODELS};
use std::collections::BTreeMap;
use Type::{Element, Text};

const SOLIDS: &[&str] = &["wall", "slab", "roof", "column", "beam", "foundation"];

struct Report {
    german: bool,
    findings: Vec<Data>,
    errors: usize,
}

impl Report {
    fn add(&mut self, code: &str, severity: &str, element: String, english: String, german: String) {
        self.errors += usize::from(severity == "error");
        let fields = [("code", Data::text(code)), ("severity", Data::text(severity)), ("element", Data::Text(element)), ("text", Data::Text(if self.german { german } else { english }))];
        self.findings.push(Data::record("finding", fields));
    }
}

/// 🔢️ A length or area as a German sentence writes it.
fn comma(value: f64) -> String {
    shown(value).replace('.', ",")
}

async fn duplicates(visits: &[Visit<'_>], report: &mut Report, pace: &mut Pace) {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for visit in visits {
        pace.tick().await;
        *seen.entry(id_of(visit.node)).or_default() += 1;
    }
    for (id, count) in seen.into_iter().filter(|(_, count)| *count > 1) {
        pace.tick().await;
        report.add("duplicateId", "error", id.clone(), format!("{id} occurs {count} times"), format!("{id} kommt {count}-mal vor"));
    }
}

async fn openings(visits: &[Visit<'_>], report: &mut Report, pace: &mut Pace) {
    for visit in visits {
        pace.tick().await;
        let hosted: Vec<&Data> = visit.node.list_at("hosted").into_iter().filter(|child| OPENINGS.contains(&child.kind())).collect();
        for (index, opening) in hosted.iter().enumerate() {
            let id = id_of(opening);
            if let Some(overrun) = outside(opening, visit.node) {
                let (extent, host) = (if overrun.across { "Höhe" } else { "Länge" }, id_of(visit.node));
                let german = format!("{id} liegt außerhalb seines Bauteils {host}: {} bis {} m bei {} m {extent}", comma(overrun.from), comma(overrun.to), comma(overrun.limit));
                report.add("openingOutsideHost", "error", id.clone(), overrun.sentence(opening.kind(), visit.node.kind()), german);
            }
            for other in &hosted[index + 1..] {
                pace.tick().await;
                if overlap(rectangle(opening), rectangle(other)) {
                    report.add("openingOverlap", "error", id.clone(), format!("{id} overlaps {}", id_of(other)), format!("{id} überschneidet {}", id_of(other)));
                }
            }
        }
        if OPENINGS.contains(&visit.node.kind()) && visit.parent.is_some_and(|parent| visits[parent].node.list_at("hosted").is_empty()) {
            let id = id_of(visit.node);
            report.add("openingWithoutHost", "warning", id.clone(), format!("{id} is not placed in a host"), format!("{id} sitzt in keinem Bauteil"));
        }
    }
}

async fn spaces(visits: &[Visit<'_>], report: &mut Report, pace: &mut Pace) {
    for story in visits.iter().filter(|visit| visit.node.kind() == "story") {
        let mut placed: Vec<([f64; 4], String)> = Vec::new();
        for space in story.node.list_at("spaces") {
            pace.tick().await;
            let (x, y, width) = (space.number("x"), space.number("y"), space.number("width"));
            if width > 0.0 {
                placed.push(([x, y, x + width, y + space.number("area") / width], id_of(space)));
            }
        }
        placed.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]).then_with(|| a.1.cmp(&b.1)));
        for (index, (bounds, id)) in placed.iter().enumerate() {
            for (other, other_id) in placed[index + 1..].iter().take_while(|(other, _)| other[0] < bounds[2]) {
                pace.tick().await;
                if overlap(*bounds, *other) {
                    let shared = (bounds[2].min(other[2]) - bounds[0].max(other[0])) * (bounds[3].min(other[3]) - bounds[1].max(other[1]));
                    report.add("spaceOverlap", "error", id.clone(), format!("{id} overlaps {other_id} by {} m²", shown(shared)), format!("{id} überschneidet {other_id} um {} m²", comma(shared)));
                }
            }
        }
    }
}

async fn materials(visits: &[Visit<'_>], report: &mut Report, pace: &mut Pace) {
    for visit in visits.iter().filter(|visit| SOLIDS.contains(&visit.node.kind())) {
        pace.tick().await;
        if visit.node.get("material").is_none() && visit.node.list_at("layers").is_empty() {
            let id = id_of(visit.node);
            report.add("missingMaterial", "warning", id.clone(), format!("{id} has no material"), format!("{id} hat kein Material"));
        }
    }
}

async fn check(args: &Arguments, pace: &mut Pace) -> Outputs {
    let german = args.choice("language", &["en", "de"])? == "de";
    let visits = walk(args.element("model", MODELS)?, pace).await?;
    let mut report = Report { german, findings: Vec::new(), errors: 0 };
    duplicates(&visits, &mut report, pace).await;
    openings(&visits, &mut report, pace).await;
    spaces(&visits, &mut report, pace).await;
    materials(&visits, &mut report, pace).await;
    let count = report.findings.len();
    Ok(vec![("findings", Data::list(report.findings)), ("count", number(count as f64)), ("passed", boolean(report.errors == 0))])
}

pub static DEFINITIONS: &[Definition] = &[Definition {
    id: "bim.check.model",
    name: "Check Model",
    abbreviation: "Chk",
    icon: "emoji:✅️",
    summary: "Finds duplicate ids, bad openings, overlaps and gaps in data",
    group: "Check",
    inputs: &[("model", Element(MODELS)), ("language", Text("en"))],
    outputs: &[("findings", &["list"]), ("count", &["number"]), ("passed", &["boolean"])],
    run: growing!(check),
}];
