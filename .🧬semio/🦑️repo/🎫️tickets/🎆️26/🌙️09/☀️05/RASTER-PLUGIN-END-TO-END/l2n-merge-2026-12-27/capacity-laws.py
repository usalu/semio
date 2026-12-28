import sys,json,re,os
A=sys.argv[1]+"/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/"
def load(p): return open(A+p).read()
def save(p,t):
    os.makedirs(os.path.dirname(A+p),exist_ok=True); open(A+p,'w').write(t)
def sub(t,old,new,count=1):
    assert t.count(old)==count,(old[:90],t.count(old)); return t.replace(old,new)
P="📌️panels/"

m=load(P+"🦀️.rs")
m=sub(m,'mod sibling_key_laws;\n','mod sibling_key_laws;\n\n#[cfg(test)]\n#[path = "🧪️tests/📏️capacity/🦀️.rs"]\nmod capacity_laws;\n')
save(P+"🦀️.rs",m)

s=load(P+"🧪️tests/🔑️sibling-keys/🦀️.rs")
s=sub(s,"fn mask() -> RasterLayerMask {","pub(super) fn mask() -> RasterLayerMask {")
s=sub(s,"fn layers(fixture: &serde_json::Value)","pub(super) fn layers(fixture: &serde_json::Value)")
i=s.index("            duplicates(inspection::render_image(")
s=s[:i]+'''            for (panel, tree) in [("arrange", inspection::render_arrange(&snapshot, &config, &selected, labels)), ("selection", inspection::render_selection(&snapshot, &config, &selected, labels)), ("filter", inspection::render_filter(&snapshot, &config, &selected, labels)), ("colors", inspection::render_colors(&config, &selected, labels))] {
                duplicates(tree.unwrap_or_else(|error| panic!("{}: {error:?}", context(panel))), &context(panel), &mut found);
            }
'''+s[i:]
save(P+"🧪️tests/🔑️sibling-keys/🦀️.rs",s)

points=[[i*17,i*17] for i in range(16)]
fx={"headroomPercent":10,"moveIntoGroups":16,"guides":12,"curvePoints":points,
 "recentColors":"#000001 #000002 #000003 #000004 #000005 #000006 #000007 #000008",
 "style":{"dropShadow":{"color":"#000000","opacity":0.5,"offsetX":4.0,"offsetY":4.0,"blur":8.0},"outline":{"color":"#000000ff","width":3.0,"position":"outside"},"innerShadow":{"color":"#000000","opacity":0.5,"offsetX":4.0,"offsetY":4.0,"blur":8.0},"outerGlow":{"color":"#ffffbe","opacity":0.75,"size":12.0},"innerGlow":{"color":"#ffffbe","opacity":0.75,"size":12.0},"colorOverlay":{"color":"#ff0000ff"},"gradientOverlay":{"from":"#000000ff","to":"#ffffffff","angle":90.0}}}
save(P+"🧪️tests/🧫️fixtures/🔣️capacity.json",json.dumps(fx,indent=2)+"\n")

save(P+"🧪️tests/📏️capacity/🦀️.rs",'''//! 📏️ Every panel in every state keeps headroom under the fixed UI capacities: the rows of one list and the records of one
//! tree. Tools only change tool options, which are measures and take no UI records.
use super::sibling_key_laws::{layers, mask};
use crate::config::RasterConfig;
use crate::panels::{catalogue, document, inspection, masks, style};
use crate::terminology::RasterPlayLabels;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, ViewModel};
use semio_s_artifact_raster_raster_model::{create_layer_of_kind, layer_node_id, RasterLayerNode};
use std::collections::BTreeMap;

/// 📊️ The fullest list and the fullest tree each panel reached.
#[derive(Default)]
struct Census {
    peaks: BTreeMap<&'static str, (usize, usize)>,
    over: Vec<String>,
}

impl Census {
    fn take(&mut self, panel: &'static str, state: &str, tree: UiAssemblyResult<BuiltNode>, rows: usize, records: usize) {
        let tree = tree.unwrap_or_else(|error| panic!("{panel}, {state}: {error:?}"));
        let (mut widest, mut total, mut pending) = (0, 0, vec![&tree]);
        while let Some(node) = pending.pop() {
            total += 1;
            widest = widest.max(node.children.len());
            pending.extend(node.children.iter());
        }
        let peak = self.peaks.entry(panel).or_default();
        *peak = (peak.0.max(widest), peak.1.max(total));
        if widest > rows || total > records {
            self.over.push(format!("{panel}, {state}: {widest} of {rows} rows, {total} of {records} records"));
        }
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap_or_else(|error| panic!("{panel}, {state}: {error:?}"));
    }
}

fn states(fixture: &serde_json::Value) -> Vec<(String, RasterLayerNode)> {
    let kinds: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️layer-kinds.json")).unwrap();
    let mut states = layers(&kinds);
    let mut curves = create_layer_of_kind("curves").expect("a layer kind");
    if let RasterLayerNode::Adjustment { params, .. } = &mut curves {
        *params = semio_framework_pack_json::from_json_str(&serde_json::json!({ "points": fixture["curvePoints"] }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("authored points");
    }
    states.push(("sixteen-point curves".into(), curves));
    for kind in ["pixel", "group"] {
        let mut styled = create_layer_of_kind(kind).expect("a layer kind");
        if let RasterLayerNode::Pixel { style, mask: held, .. } | RasterLayerNode::Group { style, mask: held, .. } = &mut styled {
            *style = Some(semio_framework_pack_json::from_json_str(&fixture["style"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("authored style"));
            *held = Some(mask());
        }
        states.push((format!("styled masked {kind}"), styled));
    }
    states
}

#[test]
fn every_panel_state_keeps_headroom_under_the_fixed_capacities() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️capacity.json")).unwrap();
    let filters: serde_json::Value = serde_json::from_str(include_str!("../../../🎚️config/🧪️tests/🧫️fixtures/filter-options.json")).unwrap();
    let share = 100 - fixture["headroomPercent"].as_u64().unwrap() as usize;
    let rows = semio_ui_contract::UI_FIXED_LIST_ITEMS * share / 100;
    let records = semio_ui_contract::TREE_WINDOW_BODY_NODE_BUDGET * share / 100;
    let ledger = semio_ui_contract::TREE_WINDOW_BODY_NODE_BUDGET;
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let mut filter_states: Vec<(String, semio_framework_value::DslValue)> = filters["cases"].as_array().unwrap().iter().map(|case| {
        let kind = case["filter"].as_str().unwrap();
        (kind.to_owned(), semio_s_artifact_raster_raster_editor_session::config::initial_filter_params(kind))
    }).collect();
    filter_states.push(("curves".into(), semio_framework_value::DslValue::from(serde_json::json!({ "points": fixture["curvePoints"] }))));
    let mut census = Census::default();
    for (name, layer) in states(&fixture) {
        let id = layer_node_id(&layer).to_owned();
        let mut snapshot = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
        for _ in 0..fixture["moveIntoGroups"].as_u64().unwrap() {
            snapshot.layers.push(create_layer_of_kind("group").expect("a layer kind"));
        }
        snapshot.guides = (0..fixture["guides"].as_u64().unwrap()).map(|index| semio_s_artifact_raster_raster_model::RasterGuide { axis: Default::default(), position: index as f64 }).collect();
        let other = layer_node_id(&snapshot.layers[0]).to_owned();
        snapshot.layers.push(layer);
        for target in ["pixels", "mask"] {
            for selecting in [false, true] {
                let mut config = RasterConfig { paint_target: target.into(), recent_colors: fixture["recentColors"].as_str().unwrap().into(), ..Default::default() };
                if selecting {
                    let selection = serde_json::json!({ "layerId": id, "target": target, "width": 32, "height": 32, "spans": [{ "start": 0, "length": 4, "coverage": 255 }] });
                    config.pixel_selection = Some(semio_framework_pack_json::from_json_str(&selection.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("authored selection"));
                }
                for (language, labels) in [("en", &RasterPlayLabels::NATIVE_EN), ("de", &RasterPlayLabels::NATIVE_DE)] {
                    for selected in [vec![], vec![id.clone()], vec![id.clone(), other.clone()]] {
                        let state = format!("{name}, {} selected, painting {target}, pixel selection {selecting}, {language}", selected.len());
                        census.take("inspection", &state, inspection::render(&snapshot, &config, &selected, labels), rows, records);
                        census.take("arrange", &state, inspection::render_arrange(&snapshot, &config, &selected, labels), rows, records);
                        census.take("selection", &state, inspection::render_selection(&snapshot, &config, &selected, labels), rows, records);
                        census.take("filter", &state, inspection::render_filter(&snapshot, &config, &selected, labels), rows, records);
                        census.take("colors", &state, inspection::render_colors(&config, &selected, labels), rows, records);
                        census.take("layer effects", &state, style::render(&snapshot, &config, &selected, labels), rows, records);
                        census.take("image", &state, inspection::render_image(&snapshot, &config, labels), rows, records);
                        census.take("layers", &state, document::render(&snapshot, &config, labels, &TreeWindows::for_body(&view, document::RASTER_PLAY_BODY_LAYERS)), ledger, ledger);
                        census.take("masks", &state, masks::render(&snapshot, &config, labels, &TreeWindows::for_body(&view, masks::RASTER_PLAY_BODY_MASKS)), ledger, ledger);
                        census.take("catalogue", &state, catalogue::render(labels, &TreeWindows::for_body(&view, catalogue::RASTER_PLAY_BODY_CATALOGUE)), ledger, ledger);
                    }
                    if matches!(name.as_str(), "pixel" | "masked pixel") {
                        for (kind, params) in &filter_states {
                            let drafted = RasterConfig { filter_kind: kind.clone(), filter_params: Some(params.clone()), ..config.clone() };
                            let state = format!("{name}, filter {kind}, painting {target}, pixel selection {selecting}, {language}");
                            census.take("filter", &state, inspection::render_filter(&snapshot, &drafted, std::slice::from_ref(&id), labels), rows, records);
                        }
                    }
                }
            }
        }
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
    }
    for (panel, (widest, total)) in &census.peaks {
        println!("{panel}: {widest} of {} rows, {total} of {ledger} records", semio_ui_contract::UI_FIXED_LIST_ITEMS);
    }
    assert!(census.over.is_empty(), "{}", census.over.join("\\n"));
}
''')

# selection tests follow the tabs
T=P+"🔍️inspection/🧪️tests/🎛️selection/🦀️.rs"
t=load(T)
t=sub(t,"use super::*;\n",'''use super::*;

/// 🗂️ Every tab that shows controls of the selected layers.
fn tabs(document: &RasterDocument, config: &RasterConfig, ids: &[String], labels: &RasterPlayLabels) -> Vec<BuiltNode> {
    [render(document, config, ids, labels), render_arrange(document, config, ids, labels), render_selection(document, config, ids, labels), render_filter(document, config, ids, labels), render_colors(config, ids, labels)].into_iter().map(Result::unwrap).collect()
}

/// 🔤️ The projections of the tabs under one root, retiring their trees.
fn projected(trees: Vec<BuiltNode>) -> String {
    let children: Vec<String> = trees.into_iter().map(|tree| semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap()).collect();
    format!(r#"{{"key":"","component":{{}},"children":[{}]}}"#, children.join(","))
}
''')
project=r"semio_plugin::artifact_app_laws::project_and_retire_fixture_tree\(semio_plugin::built_to_component_tree\((tree|node)\)\)\.unwrap\(\)"
image_at=t.index("fn image_panel_offers_the_document_sections_with_any_selection")
filter_test=t[:t.index("fn inspector_pixel_actions_match")]
head,tail=t[:image_at],t[image_at:]
head=re.sub(r"render\(&document,\s?&(config|RasterConfig::default\(\)),\s?(&[\w\[\]\.\(\)\-:]+?),\s?labels\)\.unwrap\(\)",lambda m:f"tabs(&document, &{m[1]}, {m[2]}, labels)",head)
head=re.sub(project,lambda m:f"projected({m[1]})",head)
head=head.replace("let mut pending = vec![&node];","let mut pending: Vec<&BuiltNode> = node.iter().collect();").replace("let mut pending=vec![&tree];","let mut pending: Vec<&BuiltNode>=tree.iter().collect();").replace("let mut pending = vec![&tree];","let mut pending: Vec<&BuiltNode> = tree.iter().collect();")
tail=sub(tail,'''            let inspector = render(&document, &RasterConfig::default(), &ids[..count.as_u64().unwrap() as usize], labels).unwrap();
            let found = keys(&inspector);
            for section in fixture["sections"].as_array().unwrap() { assert!(!found.contains(&format!("{ROOT}.{}", section["key"].as_str().unwrap())), "{count}"); }
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(inspector)).unwrap();
''','''            let inspector = tabs(&document, &RasterConfig::default(), &ids[..count.as_u64().unwrap() as usize], labels);
            let found: Vec<String> = inspector.iter().flat_map(&keys).collect();
            for section in fixture["sections"].as_array().unwrap() { assert!(!found.contains(&format!("{ROOT}.{}", section["key"].as_str().unwrap())), "{count}"); }
            projected(inspector);
''')
a=tail.index("#[test]\nfn inspector_renders_a_masked_pixel_layer_within_the_list_and_document_capacities")
b=tail.index("#[test]\nfn image_panel_view_section")
tail=tail[:a]+tail[b:]
save(T,head+tail)

F=P+"🔍️inspection/🧪️tests/🧫️fixtures/🎛️selection/🔣️.json"
x=load(F); d=json.loads(x)
new={"unmasked":{"paintTarget":"pixels","sections":{"properties":9,"transform":9,"mask":1,"actions":8,"colors":6,"filter":2,"selection":15,"operations":15}},
     "masked":{"paintTarget":"mask","sections":{"properties":9,"transform":9,"mask":12,"actions":8,"selection":15,"operations":15}}}
i=x.index('"singlePixelSections"'); j=x.index('{',i); depth=0
for k in range(j,len(x)):
    depth+={'{':1,'}':-1}.get(x[k],0)
    if depth==0: break
x=x[:j]+json.dumps(new,indent=2).replace('\n','\n  ')+x[k+1:]
json.loads(x); save(F,x)

F=P+"🔍️inspection/🧪️tests/🧫️fixtures/🎛️selection/image-panel.json"
x=load(F); d=json.loads(x)
view=d["sections"][0]; assert view["key"]=="view"
line=re.search(r'\n([ \t]*)\{[^{}]*"key":\s*"view"[^{}]*\},?',x)
assert line,x
ins=f'\n{line[1]}{{ "key": "guides", "label": "show_guides", "en": "Guides", "de": "Hilfslinien" }},'
x=x[:line.end()]+("" if line[0].endswith(",") else ",")+ins+x[line.end():]
json.loads(x); save(F,x)
T=P+"🔍️inspection/🧪️tests/🖼️image/🧪️.test.ts"
i=load(T); save(T,sub(i,"minItems: 3, maxItems: 3","minItems: 4, maxItems: 4"))
