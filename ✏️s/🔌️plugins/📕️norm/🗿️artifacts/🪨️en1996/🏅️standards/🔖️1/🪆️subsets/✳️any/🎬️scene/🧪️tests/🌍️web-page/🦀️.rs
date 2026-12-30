//! 🌍️ What a visitor of the web page sees in the 3D view: the parts each edit of the check list changes, and the size of the largest drawing.

use super::unit::{report_of, thousand_walls};
use super::*;
use scene::tessellation::{Tessellate, Tolerance};
use scene::{canonical_json, SceneEntity};

#[path = "../../../🧬️schema/🧪️tests/🌍️web-page/🦀️.rs"]
mod web_page;

fn drawn(document: &En1996Snapshot) -> StructuralScene {
    live_scene_of(document, &report_of(document))
}

/// 📋️ Every part of the opened example and, per edit, every part that is new, gone or changed, with what changed on it.
#[test]
fn the_edits_of_the_web_page_change_the_listed_parts_and_no_other() {
    let parts = |document: &En1996Snapshot| drawn(document).entities.into_iter().map(|part| (part.entity.id.clone(), part)).collect::<BTreeMap<String, SceneEntity>>();
    let ratio = |part: &SceneEntity| part.utilisation.as_ref().and_then(|shown| shown.ratio).map_or("-".to_owned(), |ratio| format!("{ratio:.2}"));
    let style = |part: &SceneEntity| format!("{:?}", part.appearance.style);
    let before = parts(&web_page::opened());
    let mut lines = vec!["edit\tpart\tchange\tutilisation\tstyle".to_owned()];
    lines.extend(before.iter().map(|(id, part)| ["", id, "opened", &ratio(part), &style(part)].join("\t")));
    for (edit, (name, _)) in web_page::EDITS.iter().enumerate() {
        let after = parts(&web_page::edited(edit));
        for id in before.keys().chain(after.keys()).collect::<std::collections::BTreeSet<_>>() {
            let (change, shown) = match (before.get(id), after.get(id)) {
                (Some(was), Some(is)) => {
                    let geometry = canonical_json(&was.geometry) != canonical_json(&is.geometry);
                    let what: Vec<&str> = [(geometry, "geometry"), (ratio(was) != ratio(is), "utilisation"), (style(was) != style(is), "style")].into_iter().filter_map(|(on, what)| on.then_some(what)).collect();
                    (what.join(" "), is)
                }
                (None, Some(is)) => ("new".to_owned(), is),
                (Some(was), None) => ("gone".to_owned(), was),
                (None, None) => continue,
            };
            if !change.is_empty() {
                lines.push([name, id.as_str(), &change, &ratio(shown), &style(shown)].join("\t"));
            }
        }
    }
    let found = lines.join("\n") + "\n";
    assert!(found == include_str!("🧫️fixtures/🌍️web-scene.tsv"), "the listed parts are not the drawn ones:\n{found}");
}

fn vertices_of(scene: &StructuralScene) -> usize {
    scene.entities.iter().map(|entity| entity.geometry.mesh(Tolerance::default(), Lod::Lod2).positions.len()).sum()
}

fn numbers(at: &str, value: &serde_json::Value, out: &mut Vec<(String, f64)>) {
    match value {
        serde_json::Value::Object(map) => map.iter().for_each(|(key, child)| numbers(&format!("{at}/{key}"), child, out)),
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, child)| numbers(&format!("{at}/{index}"), child, out)),
        serde_json::Value::Number(number) => out.push((at.to_owned(), number.as_f64().expect("a number"))),
        _ => {}
    }
}

/// 🧊️ What a browser tab holds: the opened example, the showcase, the showcase with any one number made much larger or smaller, and a thousand walls each stay below their vertex budget.
#[test]
fn every_shipped_and_extreme_document_stays_below_the_vertex_budget() {
    const OPENED: usize = 25_078;
    const EXTREME: usize = 161_061;
    const THOUSAND: usize = 1_450_128;
    let showcase = En1996Snapshot::full_showcase();
    let report = report_of(&showcase);
    let size = |document: &En1996Snapshot| {
        let scene = project(&SceneInput { document, report: &report, placements: &[], revision: SceneRevision { document_seq: 0, report_seq: 0 }, load_case: None });
        (vertices_of(&scene), scene.entities.len())
    };
    let tree = serde_json::to_value(&showcase).expect("JSON");
    let (mut leaves, mut seen) = (Vec::new(), std::collections::BTreeSet::new());
    numbers("", &tree, &mut leaves);
    leaves.retain(|(at, _)| seen.insert(at.split('/').filter(|part| part.parse::<usize>().is_err()).collect::<Vec<_>>().join("/")));
    let mut sizes = vec![("showcase".to_owned(), size(&showcase))];
    for (at, value) in leaves {
        for factor in [1e4, 100.0, 5.0, 0.1, 1e-2, 1e-4] {
            let changed = |number: serde_json::Value| {
                let mut tree = tree.clone();
                *tree.pointer_mut(&at).expect("the number") = number;
                serde_json::from_value::<En1996Snapshot>(tree).ok()
            };
            let Some(document) = changed(serde_json::json!(value * factor)).or_else(|| changed(serde_json::json!((value * factor).round() as u64))) else { continue };
            sizes.push((format!("{at} = {}", value * factor), size(&document)));
        }
    }
    sizes.sort_by_key(|(_, size)| std::cmp::Reverse(size.0));
    let (opened, thousand) = (size(&web_page::opened()), size(&thousand_walls()));
    assert!(sizes.len() > 300, "{} documents", sizes.len());
    assert!(opened.0 <= OPENED && sizes[0].1 .0 <= EXTREME && thousand.0 <= THOUSAND, "opened {opened:?}, thousand walls {thousand:?}, showcase {:?}, {:?}", sizes.iter().find(|(name, _)| name == "showcase"), &sizes[..6]);
}
