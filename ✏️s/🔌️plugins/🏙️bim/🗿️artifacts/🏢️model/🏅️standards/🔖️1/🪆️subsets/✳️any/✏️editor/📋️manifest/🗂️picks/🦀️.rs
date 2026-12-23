//! 🗂️ The pick lists behind every argument that names a document entity. An argument declares the entity kinds it takes as a reference; the host asks the document for them through the
//! `semio.argument-options` query when the picker opens. The lists read the snapshot only, never an inference.

use semio_s_artifact_bim_model_entities::editor::bim::entities::ENTITIES;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;

/// 🔎️ The document query the host asks for the rows of a reference argument: `{"kinds":[…],"language":"en"|"de"}`, answered with `[{"id","name"}]`.
pub const ARGUMENT_OPTIONS_CAPABILITY: &str = "semio.argument-options";
/// 🧱️ Every placed element.
pub const ELEMENT: &str = "element";
/// 🧩️ Every element type.
pub const TYPE: &str = "type";
/// 🌐️ Everything that has a name.
pub const ANY: &str = "any";
/// 🏷️ The codes of the classification systems.
pub const CLASSIFICATION_CODE: &str = "classification-code";

fn wanted(entity: &str, library: bool, kind: &str) -> bool {
    match kind {
        ELEMENT => !library,
        TYPE => library && entity.ends_with("-type"),
        ANY => true,
        _ => entity == kind,
    }
}

/// 📇️ The rows of the asked kinds as `(id, name)`, named in the asked language: the name of the entity, else its kind and number. A list of several kinds says the kind with each name.
pub fn options(snapshot: &ModelSnapshot, kinds: &[&str], german: bool) -> Vec<(String, String)> {
    if kinds.contains(&CLASSIFICATION_CODE) {
        return snapshot.classification_systems.values().flat_map(|system| system.entries.iter().map(move |entry| (entry.code.clone(), format!("{} {} · {}", entry.code, entry.title, system.name)))).collect();
    }
    let labels = if german { &BimLabels::NATIVE_DE } else { &BimLabels::NATIVE_EN };
    let rows: Vec<_> = ENTITIES.iter().filter(|row| kinds.iter().any(|kind| wanted(row.kind, row.library, kind))).collect();
    let mixed = rows.len() > 1;
    rows.into_iter()
        .flat_map(|row| {
            let kind = (row.label)(labels);
            (row.ids)(snapshot).into_iter().enumerate().map(move |(index, id)| {
                let name = (row.name)(snapshot, &id).filter(|name| !name.trim().is_empty());
                let label = match name {
                    Some(name) if mixed => format!("{} · {name}", kind.as_str()),
                    Some(name) => name,
                    None => format!("{} {}", kind.as_str(), index + 1),
                };
                (id, label)
            })
        })
        .collect()
}

/// 📬️ Answers one page of the argument-options query into caller-owned storage: `{"rows":[…],"next":n|null}`, at most `limit` bytes, from row `from` on; `next` is the row the following
/// page starts at.
pub fn answer(snapshot: &ModelSnapshot, capability: &str, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
    if capability != ARGUMENT_OPTIONS_CAPABILITY || !admit(1_000) {
        return None;
    }
    let request = semio_framework_pack_json::parse(std::str::from_utf8(payload).ok()?, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let kinds: Vec<&str> = request.get("kinds")?.as_array()?.iter().filter_map(semio_framework_pack_json::Value::as_str).collect();
    let german = request.get("language").and_then(semio_framework_pack_json::Value::as_str) == Some("de");
    let number = |key: &str| request.get(key).and_then(semio_framework_pack_json::Value::as_u64).map(|value| value as usize);
    let limit = number("limit").map_or(output.len(), |limit| limit.min(output.len()));
    let rows = options(snapshot, &kinds, german);
    let mut next = number("from").unwrap_or(0);
    let mut reply = String::from("{\"rows\":[");
    let start = reply.len();
    while let Some((id, name)) = rows.get(next) {
        let row = semio_framework_pack_json::to_string(&semio_framework_pack_json::object([("id".to_string(), id.as_str().into()), ("name".to_string(), name.as_str().into())]));
        if reply.len() + row.len() + 32 > limit {
            break;
        }
        if reply.len() > start {
            reply.push(',');
        }
        reply.push_str(&row);
        next += 1;
    }
    reply.push_str("],\"next\":");
    reply.push_str(&if next < rows.len() { next.to_string() } else { "null".to_string() });
    reply.push('}');
    output.get_mut(..reply.len())?.copy_from_slice(reply.as_bytes());
    Some(reply.len())
}
