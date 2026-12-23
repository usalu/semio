//! 🔎️ Model queries: elements by type, storey and property, counts, the element tree, parents and children.

use super::data::property;
use super::model::{children, copies, id_of, walk, Data, Pace, Visit};
use super::operator::{growing, number, text, Arguments, Definition, Outputs, Type, MODELS};
use std::collections::BTreeMap;
use Type::{Element, Scalar, Text};

const ROOTS: &[&str] = MODELS;

async fn found(elements: Vec<&Data>, pace: &mut Pace) -> Outputs {
    let count = number(elements.len() as f64);
    Ok(vec![("count", count), ("elements", Data::list(copies(elements, pace).await))])
}

async fn model<'a>(args: &'a Arguments, pace: &mut Pace) -> Result<Vec<Visit<'a>>, String> {
    walk(args.element("model", ROOTS)?, pace).await
}

async fn by_type(args: &Arguments, pace: &mut Pace) -> Outputs {
    let kind = args.text("type")?;
    let matching = model(args, pace).await?.into_iter().map(|visit| visit.node).filter(|node| node.kind() == kind).collect();
    found(matching, pace).await
}

async fn by_story(args: &Arguments, pace: &mut Pace) -> Outputs {
    let wanted = match args.scalar("story")? {
        Data::Text(name) => name.clone(),
        other => other.as_f64().map(|level| level.to_string()).unwrap_or_default(),
    };
    let visits = model(args, pace).await?;
    let stories: Vec<&Data> = visits.iter().map(|visit| visit.node).filter(|node| node.kind() == "story").collect();
    let story = stories
        .iter()
        .find(|story| story.string("name") == wanted)
        .or_else(|| wanted.parse::<usize>().ok().and_then(|level| stories.get(level)))
        .ok_or_else(|| format!("the model has no story {wanted}"))?;
    let parts = walk(story, pace).await?.into_iter().skip(1).map(|visit| visit.node).collect();
    found(parts, pace).await
}

async fn by_property(args: &Arguments, pace: &mut Pace) -> Outputs {
    let (set, name, value) = (args.text("set")?, args.text("name")?, args.scalar("value")?);
    let same = |other: &Data| match (other.as_f64(), value.as_f64()) {
        (Some(a), Some(b)) => a == b,
        _ => other == value,
    };
    let visits = model(args, pace).await?;
    let mut matching = Vec::new();
    for visit in visits {
        pace.tick().await;
        if property(visit.node, set, name).is_some_and(same) {
            matching.push(visit.node);
        }
    }
    found(matching, pace).await
}

async fn count(args: &Arguments, pace: &mut Pace) -> Outputs {
    let visits = model(args, pace).await?;
    let mut counts = BTreeMap::new();
    for visit in visits.iter().skip(1) {
        pace.tick().await;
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

async fn tree(args: &Arguments, pace: &mut Pace) -> Outputs {
    let visits = model(args, pace).await?;
    let (mut nodes, mut lines) = (Vec::with_capacity(visits.len()), Vec::with_capacity(visits.len()));
    for (index, visit) in visits.iter().enumerate() {
        pace.tick().await;
        let name = visit.node.string("name");
        lines.push(format!("{}{}{}{name}", "  ".repeat(visit.depth), visit.node.kind(), if name.is_empty() { "" } else { " " }));
        nodes.push(node_record(&visits, index));
    }
    Ok(vec![("nodes", Data::list(nodes)), ("text", text(lines.join("\n")))])
}

async fn position(args: &Arguments, visits: &[Visit<'_>], pace: &mut Pace) -> Result<usize, String> {
    let id = args.text("id")?;
    if id.is_empty() {
        return Ok(0);
    }
    for (index, visit) in visits.iter().enumerate() {
        pace.tick().await;
        if id_of(visit.node) == id {
            return Ok(index);
        }
    }
    Err(format!("the model has no element {id}"))
}

async fn parents(args: &Arguments, pace: &mut Pace) -> Outputs {
    let visits = model(args, pace).await?;
    let mut next = visits[position(args, &visits, pace).await?].parent;
    let mut ancestors = Vec::new();
    while let Some(index) = next {
        ancestors.push(node_record(&visits, index));
        next = visits[index].parent;
    }
    Ok(vec![("ancestors", Data::list(ancestors))])
}

async fn children_of(args: &Arguments, pace: &mut Pace) -> Outputs {
    let visits = model(args, pace).await?;
    let parts = children(visits[position(args, &visits, pace).await?].node);
    Ok(vec![("children", Data::list(copies(parts, pace).await))])
}

pub static DEFINITIONS: &[Definition] = &[
    Definition { id: "bim.query.byType", name: "Elements By Type", abbreviation: "Type", icon: "emoji:🔎️", summary: "Lists the elements of one type", group: "Query", inputs: &[("model", Element(ROOTS)), ("type", Text("wall"))], outputs: &[("elements", &["list"]), ("count", &["number"])], run: growing!(by_type) },
    Definition { id: "bim.query.byStory", name: "Elements By Story", abbreviation: "ByLv", icon: "emoji:🛗️", summary: "Lists the elements of a story given by name or index", group: "Query", inputs: &[("model", Element(ROOTS)), ("story", Scalar("0"))], outputs: &[("elements", &["list"]), ("count", &["number"])], run: growing!(by_story) },
    Definition { id: "bim.query.byProperty", name: "Elements By Property", abbreviation: "ByPr", icon: "emoji:🧲️", summary: "Lists the elements with a property of a given value", group: "Query", inputs: &[("model", Element(ROOTS)), ("set", Text("")), ("name", Text("Property")), ("value", Scalar(""))], outputs: &[("elements", &["list"]), ("count", &["number"])], run: growing!(by_property) },
    Definition { id: "bim.query.count", name: "Count Elements", abbreviation: "Cnt", icon: "emoji:🧮️", summary: "Counts the parts of a model in total and per type", group: "Query", inputs: &[("model", Element(ROOTS))], outputs: &[("count", &["number"]), ("types", &["list"]), ("counts", &["list"])], run: growing!(count) },
    Definition { id: "bim.query.tree", name: "Element Tree", abbreviation: "Tree", icon: "emoji:🌳️", summary: "Lists a model as nodes and as an indented text", group: "Query", inputs: &[("model", Element(ROOTS))], outputs: &[("nodes", &["list"]), ("text", &["text"])], run: growing!(tree) },
    Definition { id: "bim.query.parents", name: "Parents", abbreviation: "Up", icon: "emoji:👪️", summary: "Lists the ancestors of an element, nearest first", group: "Query", inputs: &[("model", Element(ROOTS)), ("id", Text(""))], outputs: &[("ancestors", &["list"])], run: growing!(parents) },
    Definition { id: "bim.query.children", name: "Children", abbreviation: "Down", icon: "emoji:👶️", summary: "Lists the direct parts of an element or of the model", group: "Query", inputs: &[("model", Element(ROOTS)), ("id", Text(""))], outputs: &[("children", &["list"])], run: growing!(children_of) },
];
