//! 🔎️ Model queries: elements by type, storey and property, counts, the element tree, parents and children.

use super::data::property;
use super::model::{children, id_of, walk, Data, Visit};
use super::operator::{number, text, Arguments, Definition, Outputs, Type, MODELS};
use std::collections::BTreeMap;
use Type::{Element, Scalar, Text};

const ROOTS: &[&str] = MODELS;

fn found(elements: Vec<&Data>) -> Outputs {
    Ok(vec![("count", number(elements.len() as f64)), ("elements", Data::list(elements.into_iter().cloned()))])
}

fn model<'a>(args: &'a Arguments) -> Result<Vec<Visit<'a>>, String> {
    walk(args.element("model", ROOTS)?)
}

fn by_type(args: &Arguments) -> Outputs {
    let kind = args.text("type")?;
    found(model(args)?.into_iter().map(|visit| visit.node).filter(|node| node.kind() == kind).collect())
}

fn by_story(args: &Arguments) -> Outputs {
    let wanted = match args.scalar("story")? {
        Data::Text(name) => name.clone(),
        other => other.as_f64().map(|level| level.to_string()).unwrap_or_default(),
    };
    let visits = model(args)?;
    let stories: Vec<&Data> = visits.iter().map(|visit| visit.node).filter(|node| node.kind() == "story").collect();
    let story = stories
        .iter()
        .find(|story| story.string("name") == wanted)
        .or_else(|| wanted.parse::<usize>().ok().and_then(|level| stories.get(level)))
        .ok_or_else(|| format!("the model has no story {wanted}"))?;
    found(walk(story)?.into_iter().skip(1).map(|visit| visit.node).collect())
}

fn by_property(args: &Arguments) -> Outputs {
    let (set, name, value) = (args.text("set")?, args.text("name")?, args.scalar("value")?);
    let same = |other: &Data| match (other.as_f64(), value.as_f64()) {
        (Some(a), Some(b)) => a == b,
        _ => other == value,
    };
    found(model(args)?.into_iter().map(|visit| visit.node).filter(|node| property(node, set, name).is_some_and(same)).collect())
}

fn count(args: &Arguments) -> Outputs {
    let visits = model(args)?;
    let mut counts = BTreeMap::new();
    for visit in visits.iter().skip(1) {
        *counts.entry(visit.node.kind()).or_insert(0_usize) += 1;
    }
    Ok(vec![
        ("count", number(visits.len() as f64 - 1.0)),
        ("types", Data::list(counts.keys().map(|kind| text(*kind)))),
        ("counts", Data::list(counts.values().map(|count| number(*count as f64)))),
    ])
}

fn node_record(visits: &[Visit], index: usize) -> Data {
    let visit = &visits[index];
    let parent = visit.parent.map(|parent| id_of(visits[parent].node)).unwrap_or_default();
    Data::record("node", [("id", Data::Text(id_of(visit.node))), ("type", Data::text(visit.node.kind())), ("name", Data::text(visit.node.string("name"))), ("parent", Data::Text(parent)), ("depth", Data::Integer(visit.depth as i64))])
}

fn tree(args: &Arguments) -> Outputs {
    let visits = model(args)?;
    let lines: Vec<String> = visits
        .iter()
        .map(|visit| {
            let name = visit.node.string("name");
            format!("{}{}{}{name}", "  ".repeat(visit.depth), visit.node.kind(), if name.is_empty() { "" } else { " " })
        })
        .collect();
    Ok(vec![("nodes", Data::list((0..visits.len()).map(|index| node_record(&visits, index)))), ("text", text(lines.join("\n")))])
}

fn position(args: &Arguments, visits: &[Visit]) -> Result<usize, String> {
    let id = args.text("id")?;
    if id.is_empty() {
        return Ok(0);
    }
    visits.iter().position(|visit| id_of(visit.node) == id).ok_or_else(|| format!("the model has no element {id}"))
}

fn parents(args: &Arguments) -> Outputs {
    let visits = model(args)?;
    let mut next = visits[position(args, &visits)?].parent;
    let mut ancestors = Vec::new();
    while let Some(index) = next {
        ancestors.push(node_record(&visits, index));
        next = visits[index].parent;
    }
    Ok(vec![("ancestors", Data::list(ancestors))])
}

fn children_of(args: &Arguments) -> Outputs {
    let visits = model(args)?;
    let parts = children(visits[position(args, &visits)?].node);
    Ok(vec![("children", Data::list(parts.into_iter().cloned()))])
}

pub static DEFINITIONS: &[Definition] = &[
    Definition { id: "bim.query.byType", name: "Elements By Type", abbreviation: "Type", icon: "emoji:🔎️", summary: "Lists the elements of one type", group: "Query", inputs: &[("model", Element(ROOTS)), ("type", Text("wall"))], outputs: &[("elements", &["list"]), ("count", &["number"])], run: by_type },
    Definition { id: "bim.query.byStory", name: "Elements By Story", abbreviation: "ByLv", icon: "emoji:🛗️", summary: "Lists the elements of a story given by name or index", group: "Query", inputs: &[("model", Element(ROOTS)), ("story", Scalar("0"))], outputs: &[("elements", &["list"]), ("count", &["number"])], run: by_story },
    Definition { id: "bim.query.byProperty", name: "Elements By Property", abbreviation: "ByPr", icon: "emoji:🧲️", summary: "Lists the elements with a property of a given value", group: "Query", inputs: &[("model", Element(ROOTS)), ("set", Text("")), ("name", Text("Property")), ("value", Scalar(""))], outputs: &[("elements", &["list"]), ("count", &["number"])], run: by_property },
    Definition { id: "bim.query.count", name: "Count Elements", abbreviation: "Cnt", icon: "emoji:🧮️", summary: "Counts the parts of a model in total and per type", group: "Query", inputs: &[("model", Element(ROOTS))], outputs: &[("count", &["number"]), ("types", &["list"]), ("counts", &["list"])], run: count },
    Definition { id: "bim.query.tree", name: "Element Tree", abbreviation: "Tree", icon: "emoji:🌳️", summary: "Lists a model as nodes and as an indented text", group: "Query", inputs: &[("model", Element(ROOTS))], outputs: &[("nodes", &["list"]), ("text", &["text"])], run: tree },
    Definition { id: "bim.query.parents", name: "Parents", abbreviation: "Up", icon: "emoji:👪️", summary: "Lists the ancestors of an element, nearest first", group: "Query", inputs: &[("model", Element(ROOTS)), ("id", Text(""))], outputs: &[("ancestors", &["list"])], run: parents },
    Definition { id: "bim.query.children", name: "Children", abbreviation: "Down", icon: "emoji:👶️", summary: "Lists the direct parts of an element or of the model", group: "Query", inputs: &[("model", Element(ROOTS)), ("id", Text(""))], outputs: &[("children", &["list"])], run: children_of },
];
