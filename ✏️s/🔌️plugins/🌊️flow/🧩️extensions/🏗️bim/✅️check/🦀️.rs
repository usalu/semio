//! ✅️ Model checks: duplicate ids, openings outside or across each other or without a host, overlapping spaces and missing materials.

use super::model::{id_of, outside, overlap, rectangle, shown, walk, Data, Visit, OPENINGS};
use super::operator::{boolean, number, Arguments, Definition, Outputs, Type, MODELS};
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

fn duplicates(visits: &[Visit], report: &mut Report) {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for visit in visits {
        *seen.entry(id_of(visit.node)).or_default() += 1;
    }
    for (id, count) in seen.into_iter().filter(|(_, count)| *count > 1) {
        report.add("duplicateId", "error", id.clone(), format!("{id} occurs {count} times"), format!("{id} kommt {count}-mal vor"));
    }
}

fn openings(visits: &[Visit], report: &mut Report) {
    for visit in visits {
        let hosted: Vec<&Data> = visit.node.list_at("hosted").into_iter().filter(|child| OPENINGS.contains(&child.kind())).collect();
        for (index, opening) in hosted.iter().enumerate() {
            let id = id_of(opening);
            if let Some(reason) = outside(opening, visit.node) {
                report.add("openingOutsideHost", "error", id.clone(), reason, format!("{id} liegt außerhalb seines Bauteils {}", id_of(visit.node)));
            }
            for other in hosted.iter().skip(index + 1).filter(|other| overlap(rectangle(opening), rectangle(other))) {
                report.add("openingOverlap", "error", id.clone(), format!("{id} overlaps {}", id_of(other)), format!("{id} überschneidet {}", id_of(other)));
            }
        }
        if OPENINGS.contains(&visit.node.kind()) && visit.parent.is_some_and(|parent| visits[parent].node.list_at("hosted").is_empty()) {
            let id = id_of(visit.node);
            report.add("openingWithoutHost", "warning", id.clone(), format!("{id} is not placed in a host"), format!("{id} sitzt in keinem Bauteil"));
        }
    }
}

fn spaces(visits: &[Visit], report: &mut Report) {
    for story in visits.iter().filter(|visit| visit.node.kind() == "story") {
        let mut placed: Vec<([f64; 4], String)> = story
            .node
            .list_at("spaces")
            .into_iter()
            .filter(|space| space.number("width") > 0.0)
            .map(|space| {
                let (x, y, width) = (space.number("x"), space.number("y"), space.number("width"));
                ([x, y, x + width, y + space.number("area") / width], id_of(space))
            })
            .collect();
        placed.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]).then_with(|| a.1.cmp(&b.1)));
        for (index, (bounds, id)) in placed.iter().enumerate() {
            for (other, other_id) in placed[index + 1..].iter().take_while(|(other, _)| other[0] < bounds[2]).filter(|(other, _)| overlap(*bounds, *other)) {
                let shared = (bounds[2].min(other[2]) - bounds[0].max(other[0])) * (bounds[3].min(other[3]) - bounds[1].max(other[1]));
                let shared = shown(shared);
                report.add("spaceOverlap", "error", id.clone(), format!("{id} overlaps {other_id} by {shared} m²"), format!("{id} überschneidet {other_id} um {shared} m²"));
            }
        }
    }
}

fn materials(visits: &[Visit], report: &mut Report) {
    for visit in visits.iter().filter(|visit| SOLIDS.contains(&visit.node.kind())) {
        if visit.node.get("material").is_none() && visit.node.list_at("layers").is_empty() {
            let id = id_of(visit.node);
            report.add("missingMaterial", "warning", id.clone(), format!("{id} has no material"), format!("{id} hat kein Material"));
        }
    }
}

fn check(args: &Arguments) -> Outputs {
    let german = args.choice("language", &["en", "de"])? == "de";
    let visits = walk(args.element("model", MODELS)?)?;
    let mut report = Report { german, findings: Vec::new(), errors: 0 };
    duplicates(&visits, &mut report);
    openings(&visits, &mut report);
    spaces(&visits, &mut report);
    materials(&visits, &mut report);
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
    run: check,
}];
