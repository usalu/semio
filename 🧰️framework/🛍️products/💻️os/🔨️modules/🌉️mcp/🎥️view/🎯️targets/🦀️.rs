//! 🎯️ Pick targets as an agent reads them: the guest's `targets` part joined with the document, so a selection can be named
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
