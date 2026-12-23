#!/usr/bin/env python3
"""🎯️ Applies the pick-target listing (guest `targets` state part and the view tools' half) to the live tree or the build copy:
python3 apply.py live|copy. Every file is checked first; nothing is written unless all anchors fit. Re-running is a no-op."""
import json, os, sys

os.chdir('/Users/ueli/Documents/semio')
ROOT = '' if sys.argv[1:] == ['live'] else '.cache/native-mcp/src/' if sys.argv[1:] == ['copy'] else sys.exit(__doc__)
OS = '🧰️framework/🛍️products/💻️os/🔨️modules/'
MCP = OS + '🌉️mcp/'
INSTANCE = OS + '🔌️plugin/🧵️instance/'
VIEW = MCP + '🎥️view/'
writes, problems = {}, []


def read(path):
    return writes.get(path) if path in writes else open(ROOT + path, encoding='utf-8').read()


def edit(path, old, new):
    text = read(path)
    if new in text:
        return
    if text.count(old) != 1:
        problems.append(f'{path}: {text.count(old)} matches of {old[:90]!r}')
        return
    writes[path] = text.replace(old, new)


def create(path, text):
    if not os.path.exists(ROOT + path) or open(ROOT + path, encoding='utf-8').read() != text:
        writes[path] = text


edit(INSTANCE + '🖼️render/📥️staging/🧭️interaction/🦀️.rs', '''    /// 🗺️ `A::interaction_topology` for the LIVE document generation''', '''    /// 🎯️ The `targets` state part: the pick targets of every declared domain as UTF-8 JSON, from the source `selectAll`
    /// reads. A `uiTree` domain has targets only once a tree body was rendered, and `pathDelimited` ids cannot be enumerated.
    pub async fn interaction_targets(&mut self) -> Result<String, Fault> {
        let quoted = |text: &String| semio_framework_pack_json::to_json_string(text);
        let mut domains = Vec::new();
        for def in self.tools.registry.interactions().await.cloned().collect::<Vec<_>>() {
            let (hierarchy, topology) = match &def.hierarchy {
                protocol::HierarchyProvider::Flat => ("flat", self.resolve_domain_universe(&def, std::iter::empty()).await?),
                protocol::HierarchyProvider::Topology => ("topology", self.resolve_domain_universe(&def, std::iter::empty()).await?),
                protocol::HierarchyProvider::UiTree => ("uiTree", self.resolve_domain_universe(&def, std::iter::empty()).await?),
                protocol::HierarchyProvider::PathDelimited { .. } => ("pathDelimited", protocol::DomainTopology::default()),
            };
            let granularities = def.granularities.iter().map(|granularity| quoted(&granularity.id)).collect::<Vec<_>>().join(",");
            let targets = topology.ordered.iter().map(|node| format!("{{\\"id\\":{},\\"granularity\\":{},\\"parent\\":{}}}", quoted(&node.id), quoted(&node.granularity), semio_framework_pack_json::to_json_string(&node.parent))).collect::<Vec<_>>().join(",");
            domains.push(format!("{{\\"domainId\\":{},\\"hierarchy\\":\\"{hierarchy}\\",\\"granularities\\":[{granularities}],\\"targets\\":[{targets}]}}", quoted(&def.id)));
        }
        Ok(format!("{{\\"domains\\":[{}]}}", domains.join(",")))
    }

    /// 🗺️ `A::interaction_topology` for the LIVE document generation''')

edit(INSTANCE + '🔌️plugin-app-impl/🦀️.rs', '''            "config" => json(self.stores.config_store.snapshot_json())?.into_bytes(),''', '''            "targets" => self.render_ctx().interaction_targets().await?.into_bytes(),
            "config" => json(self.stores.config_store.snapshot_json())?.into_bytes(),''')

SCHEMA = MCP + '🧬️schema/🎥️view-tool-schemas/🦀️.rs'
edit(SCHEMA, 'pub const VIEW_FACETS: [&str; 6] = ["view", "selection", "config", "windowConfigs", "draft", "verbs"];', 'pub const VIEW_FACETS: [&str; 7] = ["view", "selection", "config", "windowConfigs", "draft", "verbs", "targets"];')
edit(SCHEMA, '''        "verbQuery": { "type": "string" },''', '''        "verbQuery": { "type": "string" },
        "targetCursor": { "type": "string", "pattern": "^[0-9]+$" },''')
edit(SCHEMA, '''pub fn view_get_output_shape() -> serde_json::Value {''', '''/// 🎯️ The `targets` facet's value inside `untrusted.content`: what a selection of each interaction domain may name.
pub fn view_targets_shape() -> serde_json::Value {
    let text_or_null = serde_json::json!({ "type": ["string", "null"] });
    serde_json::json!({
        "type": "object",
        "properties": {
            "domains": { "type": "array", "items": {
                "type": "object",
                "properties": {
                    "domainId": { "type": "string" },
                    "hierarchy": { "enum": ["flat", "topology", "uiTree", "pathDelimited"] },
                    "granularities": { "type": "array", "items": { "type": "string" } },
                    "total": { "type": "integer" },
                    "reason": { "type": ["object", "null"], "properties": { "code": { "enum": ["rendered-tree-only", "not-enumerable", "app-lists-none", "document-has-none"] }, "en": { "type": "string" }, "de": { "type": "string" } }, "required": ["code", "en", "de"], "additionalProperties": false },
                },
                "required": ["domainId", "hierarchy", "granularities", "total", "reason"],
                "additionalProperties": false,
            } },
            "items": { "type": "array", "items": {
                "type": "object",
                "properties": { "domainId": { "type": "string" }, "id": { "type": "string" }, "granularity": { "type": "string" }, "parent": text_or_null, "documentId": text_or_null, "label": text_or_null },
                "required": ["domainId", "id", "granularity", "parent", "documentId", "label"],
                "additionalProperties": false,
            } },
            "total": { "type": "integer" },
            "nextCursor": text_or_null,
        },
        "required": ["domains", "items", "total", "nextCursor"],
        "additionalProperties": false,
    })
}

pub fn view_get_output_shape() -> serde_json::Value {''')

create(VIEW + '🎯️targets/🦀️.rs', '''//! 🎯️ Pick targets as an agent reads them: the guest's `targets` part joined with the document, so a selection can be named
//! by the ids the editor's tree and canvas use or by a document id that stands for exactly one of them.

use serde_json::{Value, json};
use std::collections::HashMap;

/// 🚧️ Why a domain of one hierarchy lists no target, in both languages.
fn reason(hierarchy: &str) -> Value {
    let (code, en, de) = match hierarchy {
        "uiTree" => ("rendered-tree-only", "These targets exist only in a rendered tree, which the headless session does not draw. `framework.selectAll` followed by `selection` lists them only where the editor defines its own select-all.", "Diese Ziele gibt es nur in einem gezeichneten Baum, den die Sitzung ohne Oberfläche nicht zeichnet. `framework.selectAll` und danach `selection` listen sie nur dort auf, wo der Editor ein eigenes «Alles auswählen» festlegt."),
        "pathDelimited" => ("not-enumerable", "The ids of this domain are paths the editor cannot enumerate. A pick takes a path as given; `framework.selectAll` followed by `selection` lists only what the editor defines.", "Die Ids dieses Bereichs sind Pfade, die der Editor nicht aufzählen kann. Eine Auswahl nimmt einen Pfad, wie er ist; `framework.selectAll` und danach `selection` listen nur auf, was der Editor festlegt."),
        "flat" => ("app-lists-none", "The editor lists no entries for this domain. Try `framework.selectAll` followed by `selection`.", "Der Editor führt für diesen Bereich keine Einträge auf. `framework.selectAll` und danach `selection` versuchen."),
        _ => ("document-has-none", "The document holds nothing selectable in this domain.", "Das Dokument enthält in diesem Bereich nichts Auswählbares."),
    };
    json!({ "code": code, "en": en, "de": de })
}

/// 🏷️ Every object of `document` that carries a string `id`, with its `name`, `label` or `title`.
fn document_nodes<'document>(document: &'document Value, nodes: &mut HashMap<&'document str, Option<&'document str>>) {
    match document {
        Value::Object(fields) => {
            if let Some(id) = fields.get("id").and_then(Value::as_str) {
                nodes.entry(id).or_insert_with(|| ["name", "label", "title"].iter().find_map(|key| fields.get(*key).and_then(Value::as_str)));
            }
            fields.values().for_each(|field| document_nodes(field, nodes));
        }
        Value::Array(items) => items.iter().for_each(|item| document_nodes(item, nodes)),
        _ => {}
    }
}

/// 🔗️ The document node `target` stands for: its own id, or the longest `:`-separated tail of it that is one.
fn stands_for<'target>(target: &'target str, nodes: &HashMap<&str, Option<&str>>) -> Option<&'target str> {
    std::iter::once(target).chain(target.match_indices(':').map(|(at, _)| &target[at + 1..])).find(|tail| nodes.contains_key(*tail))
}

/// 📇️ Every domain and every target, unpaged.
pub(crate) struct Listing {
    domains: Vec<Value>,
    items: Vec<Value>,
}

impl Listing {
    pub(crate) fn new(guest: &Value, document: &Value) -> Self {
        let mut nodes = HashMap::new();
        document_nodes(document, &mut nodes);
        let (mut domains, mut items) = (Vec::new(), Vec::new());
        for domain in guest["domains"].as_array().into_iter().flatten() {
            let targets = domain["targets"].as_array().map(Vec::as_slice).unwrap_or_default();
            let why = if targets.is_empty() { reason(domain["hierarchy"].as_str().unwrap_or_default()) } else { Value::Null };
            domains.push(json!({ "domainId": domain["domainId"], "hierarchy": domain["hierarchy"], "granularities": domain["granularities"], "total": targets.len(), "reason": why }));
            for target in targets {
                let document_id = target["id"].as_str().and_then(|id| stands_for(id, &nodes));
                let label = document_id.and_then(|id| nodes.get(id).copied().flatten());
                items.push(json!({ "domainId": domain["domainId"], "id": target["id"], "granularity": target["granularity"], "parent": target["parent"], "documentId": document_id, "label": label }));
            }
        }
        Self { domains, items }
    }

    /// 📄️ Every domain with one page of the targets.
    pub(crate) fn page(&self, cursor: Option<&str>, limit: usize) -> Value {
        let start = cursor.and_then(|cursor| cursor.parse::<usize>().ok()).unwrap_or(0).min(self.items.len());
        let end = start.saturating_add(limit).min(self.items.len());
        json!({ "domains": self.domains, "items": self.items[start..end], "total": self.items.len(), "nextCursor": (end < self.items.len()).then(|| end.to_string()) })
    }

    /// 🔁️ `input` with every dropped id replaced by the one target of its domain that stands for it, and what replaced what;
    /// `None` when any dropped id stands for no target or for several.
    pub(crate) fn translate(&self, input: &Value, dropped: &Value) -> Option<(Value, Value)> {
        let mut targets = match &input["targets"] {
            Value::String(encoded) => serde_json::from_str::<Value>(encoded).ok()?,
            targets => targets.clone(),
        };
        let mut mapped = serde_json::Map::new();
        for dropped in dropped.as_array()?.iter().filter_map(Value::as_str) {
            let mut stand_ins = self.items.iter().filter(|item| item["domainId"] == input["domainId"] && item["documentId"] == dropped);
            let (only, None) = (stand_ins.next()?, stand_ins.next()) else { return None };
            for target in targets.as_array_mut()?.iter_mut().filter(|target| target["id"] == dropped) {
                target["id"] = only["id"].clone();
                target["granularity"] = only["granularity"].clone();
            }
            mapped.insert(dropped.to_string(), only["id"].clone());
        }
        if mapped.is_empty() {
            return None;
        }
        let mut translated = input.clone();
        translated["targets"] = json!(targets.to_string());
        Some((translated, Value::Object(mapped)))
    }
}
''')

V = VIEW + '🦀️.rs'
edit(V, '''#[path = "🪟️session/🦀️.rs"]
pub mod session;
''', '''#[path = "🪟️session/🦀️.rs"]
pub mod session;
#[path = "🎯️targets/🦀️.rs"]
pub(crate) mod targets;
''')
edit(V, '''fn wanted_facets(arguments: &Value)''', '''/// 📇️ Reads the guest's pick targets and, when it lists any, the document they stand for.
fn read_listing(actions: &ActionAdapter, instance: u32) -> Result<targets::Listing, GatewayError> {
    let part = |name: &str| match actions.view_exchange(instance, AppCommand::ReadDecodedState { query: json!({ "part": name }) }, &scope())? {
        AppFrame::State(value) => Ok(value),
        other => Err(internal(format!("unexpected frame from a `{name}` read: {other:?}"))),
    };
    let guest = part("targets")?;
    let listed = guest["domains"].as_array().is_some_and(|domains| domains.iter().any(|domain| domain["targets"].as_array().is_some_and(|targets| !targets.is_empty())));
    let document = if listed { part("document")? } else { Value::Null };
    Ok(targets::Listing::new(&guest, &document))
}

fn targets_facet(actions: &ActionAdapter, instance: u32, arguments: &Value) -> Result<Value, GatewayError> {
    let limit = usize::try_from(arguments["limit"].as_u64().unwrap_or(VIEW_VERB_PAGE.0).min(VIEW_VERB_PAGE.1)).map_err(internal)?;
    facet(read_listing(actions, instance).map(|listing| AppFrame::State(listing.page(arguments["targetCursor"].as_str(), limit))))
}

fn wanted_facets(arguments: &Value)''')
edit(V, '''    if reads.is_empty() {
        return Ok(report);
    }
    let mut content = serde_json::Map::new();
    let total = reads.len();
    for (index, (name, command)) in''', '''    let targets = wanted.contains(&"targets");
    if reads.is_empty() && !targets {
        return Ok(report);
    }
    let mut content = serde_json::Map::new();
    let total = reads.len() + usize::from(targets);
    for (index, (name, command)) in''')
edit(V, '''        content.insert(name.to_string(), facet(actions.view_exchange(editor.instance, command, &scope()))?);
    }
''', '''        content.insert(name.to_string(), facet(actions.view_exchange(editor.instance, command, &scope()))?);
    }
    if targets {
        publish_call_progress((total - 1) as f64 / total as f64, "targets");
        content.insert("targets".to_string(), targets_facet(actions, editor.instance, arguments)?);
    }
''')
start = '''        let command = AppCommand::View(ViewRequest::Run { capability_id: capability_id.clone(), input, view_state: model.clone() });
        match actions.view_exchange(editor.instance, command, &scope())? {
'''
text = read(V)
if 'let run = |input: Value|' not in text:
    a = text.find(start)
    b = text.find('''    actions.store_view_session(editor.instance, model);
    Ok(report)
}''', a)
    if a < 0 or b < 0:
        problems.append(f'{V}: the view session run block is not where it was')
    else:
        writes[V] = text[:a] + '''        let run = |input: Value| -> Result<Value, GatewayError> {
            let command = AppCommand::View(ViewRequest::Run { capability_id: capability_id.clone(), input, view_state: model.clone() });
            match actions.view_exchange(editor.instance, command, &scope())? {
                AppFrame::View(ViewReply::Ran { output, mutations, diagnostics }) => Ok(json!({ "capabilityId": capability_id, "status": "SUCCEEDED", "mutations": mutations, "untrusted": untrusted_capability_output(json!({ "output": output, "diagnostics": diagnostics }), None, Some(&editor.artifact_kind)) })),
                other => Err(internal(format!("unexpected frame from the view session: {other:?}"))),
            }
        };
        let kept = |input: &Value| -> Result<(), GatewayError> { match actions.view_exchange(editor.instance, AppCommand::View(ViewRequest::ReadSelection), &scope())? {
            AppFrame::View(ViewReply::Selection(selection)) => require_kept_pick(input, &selection),
            other => Err(internal(format!("unexpected frame from a selection read: {other:?}"))),
        } };
        let ran = run(input.clone())?;
        match (capability_id == PICK_VERB).then(|| kept(&input)) {
            Some(Err(refusal)) if refusal.code == GatewayErrorCode::NotFound => {
                let Some((translated, mapped)) = read_listing(actions, editor.instance).ok().and_then(|listing| listing.translate(&input, &refusal.details["dropped"])) else { return Err(refusal) };
                let mut ran = run(translated.clone())?;
                kept(&translated)?;
                ran["mappedTargets"] = mapped;
                ran
            }
            Some(checked) => checked.map(|()| ran)?,
            None => ran,
        }
    };
''' + text[b:]
edit(V, "`framework.selectAll` (it replaces the selection) followed by view_get's `selection` lists them", "view_get's `targets` lists every selectable id with the document id it stands for")

edit(VIEW + '🐚️live/🦀️.rs', '''        if reads.is_empty() {
            return Ok(report);
        }
        let mut content = serde_json::Map::new();''', '''        let targets = wanted.contains(&"targets");
        if reads.is_empty() && !targets {
            return Ok(report);
        }
        let mut content = serde_json::Map::new();
        if targets {
            content.insert("targets".to_string(), json!({ "status": "unavailable", "code": GatewayErrorCode::PreconditionFailed, "message": "a live shell session does not list pick targets; call view_get without instanceId scope or read the headless session — Eine Sitzung in einer laufenden Oberfläche listet keine Auswahlziele auf" }));
        }''')

edit(MCP + '💡️inference/🧰️capability-declarations/🦀️.rs', "which may differ from the document id: framework.selectAll followed by view_get's selection lists them.", "which may differ from the document id: view_get's targets lists them with the document id each stands for, and a document id that stands for exactly one of them is accepted.")
edit(MCP + '💡️inference/🧰️capability-declarations/🦀️.rs', "die von der Dokument-Id abweichen kann: framework.selectAll und danach die Auswahl von view_get listen sie auf.", "die von der Dokument-Id abweichen kann: targets von view_get listet sie mit der jeweiligen Dokument-Id auf, und eine Dokument-Id, die für genau eines davon steht, wird angenommen.")

node = lambda i, g='block', p=None: {'id': i, 'granularity': g, 'parent': p}
domain = lambda name, kind, targets: {'domainId': name, 'hierarchy': kind, 'granularities': ['block'], 'targets': targets}
pick = lambda name, *ids: {'domainId': name, 'targets': json.dumps([{'granularity': 'block', 'id': i} for i in ids]), 'merge': 'replace'}
document = {'id': 'doc', 'blocks': [{'id': 'a', 'name': 'Title'}, {'id': 'g', 'label': 'Group', 'children': [{'id': 'b'}]}], 'faces': [{'id': 'f'}]}
rows = [
    {'id': 'topology', 'guest': {'domains': [domain('blocks', 'topology', [node('row:a'), node('row:g'), node('row:b', p='row:g'), node('elsewhere')])]},
     'reasons': [None], 'items': [['row:a', 'a', 'Title'], ['row:g', 'g', 'Group'], ['row:b', 'b', None], ['elsewhere', None, None]],
     'picks': [{'input': pick('blocks', 'a'), 'dropped': ['a'], 'mapped': {'a': 'row:a'}}, {'input': pick('blocks', 'zz'), 'dropped': ['zz'], 'mapped': None}]},
    {'id': 'flat', 'guest': {'domains': [domain('faces', 'flat', [node('f'), node('face:f')]), domain('tiles', 'flat', [])]},
     'reasons': [None, 'app-lists-none'], 'items': [['f', 'f', None], ['face:f', 'f', None]],
     'picks': [{'input': pick('faces', 'x:f'), 'dropped': ['f'], 'mapped': None}]},
    {'id': 'uiTree', 'guest': {'domains': [domain('nodes', 'uiTree', [])]}, 'reasons': ['rendered-tree-only'], 'items': [], 'picks': [{'input': pick('nodes', 'a'), 'dropped': ['a'], 'mapped': None}]},
    {'id': 'pathDelimited', 'guest': {'domains': [domain('paths', 'pathDelimited', [])]}, 'reasons': ['not-enumerable'], 'items': [], 'picks': []},
    {'id': 'empty-topology', 'guest': {'domains': [domain('blocks', 'topology', [])]}, 'reasons': ['document-has-none'], 'items': [], 'picks': []},
]
create(VIEW + '🧪️tests/🧫️fixtures/targets.json', json.dumps({'document': document, 'rows': rows}, indent=2, ensure_ascii=False) + '\n')

T = VIEW + '🧪️tests/🔬️quick/🦀️.rs'
text = read(T)
if 'fn pick_targets_are_listed_and_translated_as_the_fixture_says' not in text:
    writes[T] = text + '''
#[test]
fn pick_targets_are_listed_and_translated_as_the_fixture_says() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/targets.json")).expect("fixture");
    for row in fixture["rows"].as_array().expect("rows") {
        let listing = crate::view::targets::Listing::new(&row["guest"], &fixture["document"]);
        let page = listing.page(None, 200);
        assert!(accepts(semio_os_mcp_schema::schema::view_targets_shape(), &page), "{}: {page}", row["id"]);
        let reasons: Vec<Value> = page["domains"].as_array().expect("domains").iter().map(|domain| domain["reason"]["code"].clone()).collect();
        assert_eq!(json!(reasons), row["reasons"], "{}", row["id"]);
        let items: Vec<Value> = page["items"].as_array().expect("items").iter().map(|item| json!([item["id"], item["documentId"], item["label"]])).collect();
        assert_eq!(json!(items), row["items"], "{}", row["id"]);
        for pick in row["picks"].as_array().expect("picks") {
            let mapped = listing.translate(&pick["input"], &pick["dropped"]).map_or(Value::Null, |(_, mapped)| mapped);
            assert_eq!(mapped, pick["mapped"], "{} {}", row["id"], pick["input"]);
        }
        let paged: Vec<Value> = (0..page["total"].as_u64().expect("total")).map(|at| listing.page(Some(&at.to_string()), 1)["items"][0].clone()).collect();
        assert_eq!(json!(paged), page["items"], "{} pages", row["id"]);
    }
}
'''

edit(INSTANCE + '🖼️render/📦️packages/🦀️rust/Cargo.toml', 'semio-framework = { path = "../../../../../../../../📦️packages/🦀️rust" }\n', 'semio-framework = { path = "../../../../../../../../📦️packages/🦀️rust" }\nsemio-framework-pack-json = { path = "../../../../../../../../🔨️modules/🎒️pack/🔤️json/📦️packages/🦀️rust" }\n')

if problems:
    sys.exit('\n'.join(problems))
for path, text in writes.items():
    os.makedirs(os.path.dirname(ROOT + path), exist_ok=True)
    open(ROOT + path, 'w', encoding='utf-8').write(text)
    print('wrote', path)
