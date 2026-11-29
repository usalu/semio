//! 🔮️ Mutation oracle for this subset — every mutation kind the subset declares, performed by the
//! registered reference implementation so the subject's own mutation has an independent result to
//! be compared against instead of being checked against its own reading.
//!
//! The vocabulary is per SUBSET, not per artifact: two standards of the same format declare
//! different mutations, and a subset that shares an implementation with another reaches it through
//! the shared `document` module rather than by copying it.
//!
//! Two entry points: [`oracle_apply_mutation`] performs the FORWARD mutation (the `mutate-<kind>`
//! scenarios), [`oracle_apply_mutation_inverse`] performs the forward mutation and then its
//! computed inverse in sequence (the `inverse-<kind>` scenarios) — the same "apply, then apply the
//! inverse, land back on the start" law `PdfMutation::inverse` proves at the Rust-model level,
//! proven here independently against the registered reference library.
//!
//! @see ../🔣️oracle.json — the mutation catalog this module is measured against.
//! @see ../🧬️schema/🧬️mutations/🦀️.rs — the mutation vocabulary itself (`PdfMutation::KINDS`).

use semio_repo_test_host::Json;

//#region 🔖️Vocabulary
/// 🧾️ Kebab-case spelling of every variant this subset's `PdfMutation` declares, in declaration
/// order. The `pdf-1-7-base` catalog is measured against this exact list, and the production-side
/// `KINDS` carries `kinds_const_matches_enum_variants_in_declaration_order`, which proves enum,
/// constant and manifest never drift apart. Declared here rather than in the case adapter so the
/// adapter, this module's own tests and any future host all read ONE list.
pub const KINDS: &[&str] = &["insert-page", "remove-page", "set-page-media-box", "set-page-crop-box", "append-page-content", "set-info", "insert-object", "remove-object", "set-object-value", "set-dict-entry", "remove-dict-entry", "set-trailer-entry", "remove-trailer-entry", "move-page", "set-page-content", "set-page-rotation"];

/// 👁️ The ONE declared kind whose forward effect no semantic projection of a PDF can carry, with
/// the reason and the fix.
///
/// `InsertObject { id, value, index: None }` adds an indirect object and links it to nothing. ISO 32000-1 §7.5.4
/// makes a conforming reader reach objects only by following references from the trailer's `/Root`
/// and `/Info`, so an object nothing references is unreachable and changes nothing readable: page
/// count, page geometry, page content, metadata and the whole resolved object graph all stay where
/// they were. This is not a thin projection — it was measured on the real thesis, which carries
/// 3,173 objects, 3,173 references and ZERO orphans and ZERO dangling references, so there is no
/// id in the file at which an insertion could land somewhere already pointed at. The vocabulary is
/// what cannot express it: `InsertObject` carries no reference site, and only `SetDictEntry` can
/// create one. Widening it to carry the linking site (or requiring the pair) is the fix, and it
/// belongs to whoever owns `../🧬️schema/🧬️mutations/🦀️.rs`. Its INVERSE is still under the
/// full law, and so is every other kind — this exempts one kind from one law, not from the case.
pub const UNOBSERVABLE: &[&str] = &["insert-object"];
//#endregion 🔖️Vocabulary


//#region 🔖️Oracles
mod oracles {
    use semio_s_plugin_stdio_document_test_oracle::{self, oracle_delete_page, oracle_replace_metadata};
    use lopdf::content::{Content, Operation};
    use lopdf::{Dictionary, Document, Object, ObjectId, Stream, StringFormat};
    use semio_repo_test_host::Json;

    //#region 🔖️JsonValue
    /// 🔎️ The leaf wire's `PdfObject` — `{"kind": "null"|"bool"|"int"|"real"|"str"|"name"|"array"|"dict"|"ref"|"stream", …}`
    /// with newtype payloads under `value` and the `real`/`ref` records flattened — read into `lopdf`'s own object. It is
    /// the very JSON the subject decodes (this crate never depends on the production crate that owns `PdfObject`), so a
    /// row means the same thing on both sides. A stream is only accepted with its logical filter chain empty.
    fn json_to_object(value: &Json) -> Result<Object, String> {
        Ok(match value.str("kind").as_str() {
            "null" => Object::Null,
            "bool" => Object::Boolean(matches!(value.get("value"), Some(Json::Bool(true)))),
            "int" => Object::Integer(number_field(value, "value") as i64),
            "real" => Object::Real(decimal_to_f32(value)?),
            "str" => Object::String(byte_array(value.get("value"))?, StringFormat::Literal),
            "name" => Object::Name(value.str("value").into_bytes()),
            "array" => Object::Array(value.array("value").iter().map(json_to_object).collect::<Result<_, _>>()?),
            "dict" => Object::Dictionary(json_to_dictionary(&value.array("value"))?),
            "ref" => Object::Reference(json_object_id(value)),
            "stream" if value.array("filters").is_empty() => Object::Stream(Stream::new(json_to_dictionary(&value.array("dict"))?, byte_array(value.get("data"))?)),
            "stream" => return Err("a stream with a logical filter chain is outside this oracle's object grammar".to_string()),
            other => return Err(format!("{other:?} is not a PdfObject kind")),
        })
    }

    fn json_to_dictionary(entries: &[Json]) -> Result<Dictionary, String> {
        let mut dict = Dictionary::new();
        for entry in entries {
            dict.set(entry.str("key"), json_to_object(entry.get("value").unwrap_or(&Json::Null))?);
        }
        Ok(dict)
    }

    /// 🔢️ A `PdfDecimal` wire record (`negative`, decimal `coefficient` digits, `scale`) as the `f32` `lopdf` stores.
    fn decimal_to_f32(value: &Json) -> Result<f32, String> {
        let digits = value.str("coefficient");
        let scale = number_field(value, "scale") as usize;
        let padded = format!("{digits:0>width$}", width = scale + 1);
        let (integer, fraction) = padded.split_at(padded.len() - scale);
        let sign = if matches!(value.get("negative"), Some(Json::Bool(true))) { "-" } else { "" };
        format!("{sign}{integer}.{fraction}").parse().map_err(|error| format!("PdfDecimal {digits:?}/{scale} is not a number: {error}"))
    }

    /// 🔢️ The `PdfDecimal` wire record of a stored `f32`, the inverse of [`decimal_to_f32`].
    fn f32_to_decimal(value: f32) -> Vec<(String, Json)> {
        let text = format!("{}", value.abs());
        let (integer, fraction) = text.split_once('.').unwrap_or((&text, ""));
        vec![("negative".to_string(), Json::Bool(value.is_sign_negative() && value != 0.0)), ("coefficient".to_string(), Json::String(format!("{integer}{fraction}"))), ("scale".to_string(), Json::Number(fraction.len() as f64))]
    }

    /// 🧮️ A wire byte array (`[0..=255, …]`).
    fn byte_array(value: Option<&Json>) -> Result<Vec<u8>, String> {
        match value {
            Some(Json::Array(items)) => items.iter().map(|item| match item {
                Json::Number(byte) if (0.0..=255.0).contains(byte) && byte.fract() == 0.0 => Ok(*byte as u8),
                other => Err(format!("{other:?} is not a byte")),
            }).collect(),
            other => Err(format!("{other:?} is not a byte array")),
        }
    }

    fn bytes_to_json(bytes: &[u8]) -> Json {
        Json::Array(bytes.iter().map(|byte| Json::Number(*byte as f64)).collect())
    }

    fn tagged(kind: &str, members: Vec<(String, Json)>) -> Json {
        Json::Object([("kind".to_string(), Json::String(kind.to_string()))].into_iter().chain(members).collect())
    }

    /// 🔁️ The reverse of [`json_to_object`] — captures an object's CURRENT value in the same wire before a mutation
    /// touches it, so the computed undo hands that exact value back through [`json_to_object`].
    fn object_to_json(object: &Object) -> Json {
        let entries = |dict: &Dictionary| Json::Array(dict.iter().map(|(key, value)| Json::Object(vec![("key".to_string(), Json::String(String::from_utf8_lossy(key).to_string())), ("value".to_string(), object_to_json(value))])).collect());
        match object {
            Object::Null => tagged("null", vec![]),
            Object::Boolean(value) => tagged("bool", vec![("value".to_string(), Json::Bool(*value))]),
            Object::Integer(value) => tagged("int", vec![("value".to_string(), Json::Number(*value as f64))]),
            Object::Real(value) => tagged("real", f32_to_decimal(*value)),
            Object::String(bytes, _) => tagged("str", vec![("value".to_string(), bytes_to_json(bytes))]),
            Object::Name(bytes) => tagged("name", vec![("value".to_string(), Json::String(String::from_utf8_lossy(bytes).to_string()))]),
            Object::Array(items) => tagged("array", vec![("value".to_string(), Json::Array(items.iter().map(object_to_json).collect()))]),
            Object::Dictionary(dict) => tagged("dict", vec![("value".to_string(), entries(dict))]),
            Object::Stream(stream) => tagged("stream", vec![("dict".to_string(), entries(&stream.dict)), ("data".to_string(), bytes_to_json(&stream.content)), ("filters".to_string(), Json::Array(vec![]))]),
            Object::Reference(id) => tagged("ref", vec![("num".to_string(), Json::Number(id.0 as f64)), ("gen".to_string(), Json::Number(id.1 as f64))]),
        }
    }

    fn number_field(value: &Json, key: &str) -> f64 {
        match value.get(key) {
            Some(Json::Number(number)) => *number,
            _ => 0.0,
        }
    }

    fn usize_field(value: &Json, key: &str) -> usize {
        number_field(value, key).max(0.0) as usize
    }

    fn json_object_id(value: &Json) -> ObjectId {
        let id = value.get("id").cloned().unwrap_or(value.clone());
        (number_field(&id, "num") as u32, number_field(&id, "gen") as u16)
    }

    fn media_box_field(value: &Json, key: &str) -> Option<[f32; 4]> {
        match value.get(key) {
            Some(Json::Array(items)) if items.len() == 4 => {
                let n: Vec<f32> = items
                    .iter()
                    .map(|item| match item {
                        Json::Number(number) => *number as f32,
                        _ => 0.0,
                    })
                    .collect();
                Some([n[0], n[1], n[2], n[3]])
            }
            _ => None,
        }
    }

    fn number_array(values: &[f32]) -> Json {
        Json::Array(values.iter().map(|value| Json::Number(*value as f64)).collect())
    }

    fn object(entries: Vec<(&str, Json)>) -> Json {
        Json::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
    }

    /// 🚧️ Refuses a wire record member this oracle does not reproduce, so a row can never pass on a field nobody applied.
    fn only_members(value: &Json, allowed: &[&str], what: &str) -> Result<(), String> {
        match value {
            Json::Object(entries) => entries.iter().find(|(key, _)| !allowed.contains(&key.as_str())).map_or(Ok(()), |(key, _)| Err(format!("{what} member {key:?} is outside this oracle's reference implementation"))),
            other => Err(format!("{what} must be an object, got {other:?}")),
        }
    }
    //#endregion 🔖️JsonValue

    //#region 🔖️ContentStream
    /// ✏️️ The leaf wire's `PdfOp` list written as a content stream by `lopdf`'s own encoder: the text-object operators
    /// the case's rows speak (`{"op": "beginText"|"setFont"|"moveText"|"showText"|"endText", …}`) and the wire's generic
    /// `{"op": "unknown", "operator", "operands"}`, in which this module's undo captures a page's operators verbatim. Any
    /// other operator is refused rather than skipped.
    fn content_stream(ops: &[Json]) -> Result<Vec<u8>, String> {
        let operations = ops
            .iter()
            .map(|op| {
                Ok(match op.str("op").as_str() {
                    "beginText" => Operation::new("BT", vec![]),
                    "endText" => Operation::new("ET", vec![]),
                    "setFont" => Operation::new("Tf", vec![Object::Name(op.str("name").into_bytes()), Object::Real(number_field(op, "size") as f32)]),
                    "moveText" => Operation::new("Td", vec![Object::Real(number_field(op, "tx") as f32), Object::Real(number_field(op, "ty") as f32)]),
                    "showText" => Operation::new("Tj", vec![text_operand(op.get("text").unwrap_or(&Json::Null))?]),
                    "unknown" => Operation::new(&op.str("operator"), op.array("operands").iter().map(json_to_object).collect::<Result<Vec<_>, String>>()?),
                    other => return Err(format!("content operator {other:?} is outside this oracle's text-object vocabulary")),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Content { operations }.encode().map_err(|error| format!("lopdf could not encode the content stream: {error}"))
    }

    /// 🔤️ A `PdfTextString` wire operand (`{"kind": "text", "text"}` or `{"kind": "codes", "codes"}`) as a literal string.
    fn text_operand(text: &Json) -> Result<Object, String> {
        match text.str("kind").as_str() {
            "text" => Ok(Object::string_literal(text.str("text"))),
            "codes" => Ok(Object::String(byte_array(text.get("codes"))?, StringFormat::Literal)),
            other => Err(format!("{other:?} is not a PdfTextString kind")),
        }
    }

    /// 📸️ One page's content captured operator for operator, as the wire's generic `unknown` `PdfOp` records `lopdf`
    /// decoded it — what an undo that has to put a page's own stream back carries, so [`content_stream`] re-encodes the
    /// very operators and operands the page held.
    fn page_ops(document: &Document, page_id: ObjectId) -> Result<Json, String> {
        let decoded = Content::decode(&document.get_page_content(page_id)).map_err(|error| format!("lopdf could not decode the page content: {error}"))?;
        Ok(Json::Array(decoded.operations.iter().map(|operation| object(vec![("op", Json::String("unknown".to_string())), ("operator", Json::String(operation.operator.clone())), ("operands", Json::Array(operation.operands.iter().map(object_to_json).collect()))])).collect()))
    }
    //#endregion 🔖️ContentStream

    //#region 🔖️PageTree
    fn page_id_at(document: &Document, index: usize) -> Option<ObjectId> {
        document.get_pages().get(&(index as u32 + 1)).copied()
    }

    fn pages_tree_id(document: &Document) -> Result<ObjectId, String> {
        document.catalog().map_err(|error| error.to_string())?.get(b"Pages").and_then(Object::as_reference).map_err(|error| error.to_string())
    }

    /// 🔀️ Flattens the WHOLE page order to `order`, one level directly under the top `/Pages` node
    /// -- our own snapshot model has no tree structure to preserve either (`PdfSnapshot::pages` is
    /// flat), so a real reorder/insert is expressed the same way here: every leaf's `/Parent` is
    /// repointed at the top node and its `/Kids`/`/Count` rewritten. Real, whole-document surgery,
    /// not a token edit — matches `PptxMutation::MoveSlide`'s own precedent of composing a reorder
    /// from `removed`+`added` rather than a dedicated "move" primitive.
    fn reorder_pages(document: &mut Document, order: &[ObjectId]) -> Result<(), String> {
        let tree_id = pages_tree_id(document)?;
        for &kid in order {
            if let Ok(dict) = document.get_object_mut(kid).and_then(Object::as_dict_mut) {
                dict.set("Parent", Object::Reference(tree_id));
            }
        }
        let tree = document.get_object_mut(tree_id).and_then(Object::as_dict_mut).map_err(|error| error.to_string())?;
        tree.set("Kids", Object::Array(order.iter().map(|id| Object::Reference(*id)).collect()));
        tree.set("Count", Object::Integer(order.len() as i64));
        Ok(())
    }
    //#endregion 🔖️PageTree

    //#region 🔖️PathAddressing
    /// 🔎️ Immutable walk of `path` (the wire's `PdfPathSegment` steps `{"kind":"arrayIndex","index":N}` /
    /// `{"kind":"dictKey","key":"K"}`)
    /// from object `id`'s own value down to the dict/stream-dict the leaf `key` lives in.
    fn navigate<'d>(document: &'d Document, id: ObjectId, path: &[Json]) -> Option<&'d Dictionary> {
        let mut current = document.get_object(id).ok()?;
        for segment in path {
            current = match (segment.str("kind").as_str(), current) {
                ("arrayIndex", Object::Array(items)) => items.get(usize_field(segment, "index"))?,
                ("dictKey", Object::Dictionary(dict)) => dict.get(segment.str("key").as_bytes()).ok()?,
                ("dictKey", Object::Stream(stream)) => stream.dict.get(segment.str("key").as_bytes()).ok()?,
                _ => return None,
            };
        }
        match current {
            Object::Dictionary(dict) => Some(dict),
            Object::Stream(stream) => Some(&stream.dict),
            _ => None,
        }
    }

    /// 🔧️ Mutable counterpart of [`navigate`].
    fn navigate_mut<'d>(document: &'d mut Document, id: ObjectId, path: &[Json]) -> Option<&'d mut Dictionary> {
        let mut current = document.get_object_mut(id).ok()?;
        for segment in path {
            current = match (segment.str("kind").as_str(), current) {
                ("arrayIndex", Object::Array(items)) => items.get_mut(usize_field(segment, "index"))?,
                ("dictKey", Object::Dictionary(dict)) => dict.get_mut(segment.str("key").as_bytes()).ok()?,
                ("dictKey", Object::Stream(stream)) => stream.dict.get_mut(segment.str("key").as_bytes()).ok()?,
                _ => return None,
            };
        }
        match current {
            Object::Dictionary(dict) => Some(dict),
            Object::Stream(stream) => Some(&mut stream.dict),
            _ => None,
        }
    }
    //#endregion 🔖️PathAddressing

    //#region 🔖️Forward
    /// ▶️ The 15 kinds NOT already covered by the shared `document` module's own
    /// `oracle_delete_page`/`oracle_replace_metadata` (see [`super::oracle_apply_mutation`]'s own
    /// routing) -- mutates `document` in place. Out-of-range indices / missing ids / unresolvable
    /// paths are no-ops, mirroring `apply_pdf_mutation`'s own "never panic on a stale reference"
    /// contract at the Rust-model level.
    fn apply_kind(document: &mut Document, kind: &str, params: &Json) -> Result<(), String> {
        match kind {
            "insert-page" => {
                let page = params.get("page").cloned().unwrap_or(Json::Null);
                only_members(&page, &["mediaBox", "cropBox", "rotate", "content"], "PdfPage")?;
                let media_box = media_box_field(&page, "mediaBox").ok_or("insert-page: `page.mediaBox` must be four numbers")?;
                let rotate = number_field(&page, "rotate") as i64;
                let mut order: Vec<ObjectId> = document.get_pages().into_values().collect();
                let content_id = document.add_object(Object::Stream(Stream::new(Dictionary::new(), content_stream(&page.array("content"))?)));
                let mut dict = Dictionary::new();
                dict.set("Type", Object::Name(b"Page".to_vec()));
                dict.set("MediaBox", Object::Array(media_box.iter().map(|value| Object::Real(*value)).collect()));
                if let Some(crop_box) = media_box_field(&page, "cropBox") {
                    dict.set("CropBox", Object::Array(crop_box.iter().map(|value| Object::Real(*value)).collect()));
                }
                dict.set("Rotate", Object::Integer(rotate));
                dict.set("Resources", Object::Dictionary(Dictionary::new()));
                dict.set("Contents", Object::Reference(content_id));
                let page_id = document.add_object(Object::Dictionary(dict));
                let clamped = usize_field(params, "index").min(order.len());
                order.insert(clamped, page_id);
                reorder_pages(document, &order)?;
            }
            "set-page-media-box" => {
                if let Some(page_id) = page_id_at(document, usize_field(params, "index")) {
                    if let Some(media_box) = media_box_field(params, "mediaBox") {
                        if let Ok(dict) = document.get_object_mut(page_id).and_then(Object::as_dict_mut) {
                            dict.set("MediaBox", Object::Array(media_box.iter().map(|value| Object::Real(*value)).collect()));
                        }
                    }
                }
            }
            "set-page-crop-box" => {
                if let Some(page_id) = page_id_at(document, usize_field(params, "index")) {
                    if let Ok(dict) = document.get_object_mut(page_id).and_then(Object::as_dict_mut) {
                        match media_box_field(params, "cropBox") {
                            Some(crop_box) => dict.set("CropBox", Object::Array(crop_box.iter().map(|value| Object::Real(*value)).collect())),
                            None => {
                                dict.remove(b"CropBox");
                            }
                        }
                    }
                }
            }
            "append-page-content" => {
                if let Some(page_id) = page_id_at(document, usize_field(params, "index")) {
                    document.add_page_contents(page_id, content_stream(&params.array("content"))?).map_err(|error| format!("append-page-content: {error}"))?;
                }
            }
            "insert-object" => {
                let id = json_object_id(params);
                let value = json_to_object(params.get("value").unwrap_or(&Json::Null))?;
                document.objects.entry(id).or_insert(value);
            }
            "remove-object" => {
                document.objects.remove(&json_object_id(params));
            }
            "set-object-value" => {
                let id = json_object_id(params);
                document.objects.insert(id, json_to_object(params.get("value").unwrap_or(&Json::Null))?);
            }
            "set-dict-entry" => {
                let id = json_object_id(params);
                let path = params.array("path");
                let key = params.str("key");
                let value = json_to_object(params.get("value").unwrap_or(&Json::Null))?;
                if let Some(dict) = navigate_mut(document, id, &path) {
                    dict.set(key, value);
                }
            }
            "remove-dict-entry" => {
                let id = json_object_id(params);
                let path = params.array("path");
                let key = params.str("key");
                if let Some(dict) = navigate_mut(document, id, &path) {
                    dict.remove(key.as_bytes());
                }
            }
            "set-trailer-entry" => {
                let key = params.str("key");
                let value = json_to_object(params.get("value").unwrap_or(&Json::Null))?;
                document.trailer.set(key, value);
            }
            "remove-trailer-entry" => {
                document.trailer.remove(params.str("key").as_bytes());
            }
            "move-page" => {
                let from = usize_field(params, "from");
                let mut order: Vec<ObjectId> = document.get_pages().into_values().collect();
                if from < order.len() {
                    let page_id = order.remove(from);
                    let clamped_to = usize_field(params, "to").min(order.len());
                    order.insert(clamped_to, page_id);
                    reorder_pages(document, &order)?;
                }
            }
            "set-page-content" => {
                if let Some(page_id) = page_id_at(document, usize_field(params, "index")) {
                    document.change_page_content(page_id, content_stream(&params.array("content"))?).map_err(|error| format!("set-page-content: {error}"))?;
                }
            }
            "set-page-rotation" => {
                if let Some(page_id) = page_id_at(document, usize_field(params, "index")) {
                    if let Ok(dict) = document.get_object_mut(page_id).and_then(Object::as_dict_mut) {
                        dict.set("Rotate", Object::Integer(number_field(params, "rotation") as i64));
                    }
                }
            }
            other => return Err(format!("mutation kind {other:?} has no oracle implementation")),
        }
        Ok(())
    }
    //#endregion 🔖️Forward

    //#region 🔖️Inverse
    /// ↩️ Reads `document`'s CURRENT (pre-mutation) state to build the spec that undoes `{kind,
    /// params}` -- same law `PdfMutation::inverse` proves at the Rust-model level
    /// (`apply(inverse(m, base), apply(m, base)) == base`), computed here against the reference
    /// library instead.
    ///
    /// ⚠️ An unrecognised kind is an ERROR, never "the same mutation again": a fallback that hands
    /// back `{kind, params}` unchanged is not an inverse.
    fn inverse_spec(document: &Document, kind: &str, params: &Json) -> Result<Json, String> {
        let spec = |inverse_kind: &str, inverse_params: Json| Json::Object(vec![("kind".to_string(), Json::String(inverse_kind.to_string())), ("params".to_string(), inverse_params)]);
        Ok(match kind {
            "set-info" => {
                let mut entries = Vec::new();
                if let Some(title) = info_entry(document, b"Title") {
                    entries.push(("title", Json::String(title)));
                }
                if let Some(author) = info_entry(document, b"Author") {
                    entries.push(("author", Json::String(author)));
                }
                spec("set-info", object(vec![("info", object(entries))]))
            }
            "insert-page" => {
                let clamped = usize_field(params, "index").min(document.get_pages().len());
                spec("remove-page", object(vec![("index", Json::Number(clamped as f64))]))
            }
            "remove-page" => {
                let index = usize_field(params, "index");
                match page_id_at(document, index) {
                    Some(page_id) => {
                        let media_box = document
                            .get_dictionary(page_id)
                            .ok()
                            .and_then(|dict| dict.get(b"MediaBox").ok())
                            .and_then(|value| value.as_array().ok())
                            .map(|items| items.iter().map(|item| item.as_float().unwrap_or(0.0)).collect::<Vec<f32>>())
                            .unwrap_or_else(|| vec![0.0, 0.0, 612.0, 792.0]);
                        let rotate = document.get_dictionary(page_id).ok().and_then(|dict| dict.get(b"Rotate").ok()).and_then(|value| value.as_i64().ok()).unwrap_or(0);
                        let page = object(vec![("mediaBox", number_array(&media_box)), ("rotate", Json::Number(rotate as f64)), ("content", page_ops(document, page_id)?)]);
                        spec("insert-page", object(vec![("index", Json::Number(index as f64)), ("page", page)]))
                    }
                    None => return Err(format!("remove-page index {index} has no inverse target")),
                }
            }
            "set-page-media-box" => {
                let index = usize_field(params, "index");
                let prior = page_id_at(document, index)
                    .and_then(|page_id| document.get_dictionary(page_id).ok())
                    .and_then(|dict| dict.get(b"MediaBox").ok())
                    .and_then(|value| value.as_array().ok())
                    .map(|items| items.iter().map(|item| item.as_float().unwrap_or(0.0)).collect::<Vec<f32>>())
                    .unwrap_or_else(|| vec![0.0, 0.0, 612.0, 792.0]);
                spec("set-page-media-box", object(vec![("index", Json::Number(index as f64)), ("mediaBox", number_array(&prior))]))
            }
            "set-page-crop-box" => {
                let index = usize_field(params, "index");
                match page_id_at(document, index).and_then(|page_id| document.get_dictionary(page_id).ok()).and_then(|dict| dict.get(b"CropBox").ok()).and_then(|value| value.as_array().ok()) {
                    Some(items) => {
                        let prior: Vec<f32> = items.iter().map(|item| item.as_float().unwrap_or(0.0)).collect();
                        spec("set-page-crop-box", object(vec![("index", Json::Number(index as f64)), ("cropBox", number_array(&prior))]))
                    }
                    None => spec("set-page-crop-box", object(vec![("index", Json::Number(index as f64)), ("cropBox", Json::Null)])),
                }
            }
            "append-page-content" => {
                let index = usize_field(params, "index");
                let page_id = page_id_at(document, index).ok_or_else(|| format!("{kind} index {index} has no inverse target"))?;
                spec("set-page-content", object(vec![("index", Json::Number(index as f64)), ("content", page_ops(document, page_id)?)]))
            }
            "insert-object" => spec("remove-object", object(vec![("id", params.get("id").cloned().unwrap_or(Json::Null))])),
            "remove-object" => {
                let id = json_object_id(params);
                match document.objects.get(&id) {
                    Some(value) => spec("insert-object", object(vec![("id", params.get("id").cloned().unwrap_or(Json::Null)), ("value", object_to_json(value))])),
                    None => return Err(format!("remove-object id {id:?} has no inverse target")),
                }
            }
            "set-object-value" => {
                let id = json_object_id(params);
                match document.objects.get(&id) {
                    Some(value) => spec("set-object-value", object(vec![("id", params.get("id").cloned().unwrap_or(Json::Null)), ("value", object_to_json(value))])),
                    None => spec("remove-object", object(vec![("id", params.get("id").cloned().unwrap_or(Json::Null))])),
                }
            }
            "set-dict-entry" => {
                let id = json_object_id(params);
                let path = params.array("path");
                let key = params.str("key");
                match navigate(document, id, &path).and_then(|dict| dict.get(key.as_bytes()).ok()) {
                    Some(prior) => {
                        spec("set-dict-entry", object(vec![("id", params.get("id").cloned().unwrap_or(Json::Null)), ("path", params.get("path").cloned().unwrap_or(Json::Array(vec![]))), ("key", Json::String(key)), ("value", object_to_json(prior))]))
                    }
                    None => spec("remove-dict-entry", object(vec![("id", params.get("id").cloned().unwrap_or(Json::Null)), ("path", params.get("path").cloned().unwrap_or(Json::Array(vec![]))), ("key", Json::String(key))])),
                }
            }
            "remove-dict-entry" => {
                let id = json_object_id(params);
                let path = params.array("path");
                let key = params.str("key");
                match navigate(document, id, &path).and_then(|dict| dict.get(key.as_bytes()).ok()) {
                    Some(prior) => {
                        spec("set-dict-entry", object(vec![("id", params.get("id").cloned().unwrap_or(Json::Null)), ("path", params.get("path").cloned().unwrap_or(Json::Array(vec![]))), ("key", Json::String(key)), ("value", object_to_json(prior))]))
                    }
                    None => return Err(format!("remove-dict-entry key {key:?} has no inverse target")),
                }
            }
            "set-trailer-entry" => {
                let key = params.str("key");
                match document.trailer.get(key.as_bytes()).ok() {
                    Some(prior) => spec("set-trailer-entry", object(vec![("key", Json::String(key)), ("value", object_to_json(prior))])),
                    None => spec("remove-trailer-entry", object(vec![("key", Json::String(key))])),
                }
            }
            "remove-trailer-entry" => {
                let key = params.str("key");
                match document.trailer.get(key.as_bytes()).ok() {
                    Some(prior) => spec("set-trailer-entry", object(vec![("key", Json::String(key)), ("value", object_to_json(prior))])),
                    None => return Err(format!("remove-trailer-entry key {key:?} has no inverse target")),
                }
            }
            "move-page" => {
                let from = usize_field(params, "from");
                let len = document.get_pages().len();
                if from >= len {
                    return Err(format!("move-page index {from} has no inverse target"));
                }
                let clamped_to = usize_field(params, "to").min(len.saturating_sub(1));
                spec("move-page", object(vec![("from", Json::Number(clamped_to as f64)), ("to", Json::Number(from as f64))]))
            }
            "set-page-content" => {
                let index = usize_field(params, "index");
                let page_id = page_id_at(document, index).ok_or_else(|| format!("{kind} index {index} has no inverse target"))?;
                spec("set-page-content", object(vec![("index", Json::Number(index as f64)), ("content", page_ops(document, page_id)?)]))
            }
            "set-page-rotation" => {
                let index = usize_field(params, "index");
                let prior = page_id_at(document, index).and_then(|page_id| document.get_dictionary(page_id).ok()).and_then(|dict| dict.get(b"Rotate").ok()).and_then(|value| value.as_i64().ok()).unwrap_or(0);
                spec("set-page-rotation", object(vec![("index", Json::Number(index as f64)), ("rotation", Json::Number(prior as f64))]))
            }
            other => return Err(format!("mutation kind {other:?} has no oracle inverse implementation")),
        })
    }
    //#endregion 🔖️Inverse

    //#region 🔖️Routing
    /// 🧭️ `remove-page`/`set-info` route to the shared `document` module's own reference
    /// implementation (per the fleet brief: reuse/extend it rather than duplicating).
    /// Every other kind mutates a freshly loaded [`Document`] directly via [`apply_kind`].
    pub fn apply_mutation(input: &[u8], kind: &str, params: &Json) -> Result<Vec<u8>, String> {
        match kind {
            "" => Err("mutation spec carries no `kind`".to_string()),
            "remove-page" => oracle_delete_page(input, usize_field(params, "index") as u32 + 1),
            "set-info" => {
                let info = params.get("info").cloned().unwrap_or(Json::Null);
                only_members(&info, &["title", "author"], "PdfInfo")?;
                oracle_replace_metadata(input, present_string(&info, "title").as_deref(), present_string(&info, "author").as_deref())
            }
            _ => {
                let mut document = Document::load_mem(input).map_err(|error| format!("lopdf could not parse the input: {error}"))?;
                apply_kind(&mut document, kind, params)?;
                let mut out = Vec::new();
                document.save_to(&mut out).map_err(|error| format!("lopdf could not save: {error}"))?;
                Ok(out)
            }
        }
    }

    /// 🔄️ Parses and reserializes a document without routing through a synthetic mutation.
    pub fn round_trip(input: &[u8]) -> Result<Vec<u8>, String> {
        let mut document = Document::load_mem(input).map_err(|error| format!("lopdf could not parse the input: {error}"))?;
        let mut out = Vec::new();
        document.save_to(&mut out).map_err(|error| format!("lopdf could not save: {error}"))?;
        Ok(out)
    }

    /// ↩️ Applies `{kind, params}` and then its computed inverse, in sequence, and returns the
    /// re-serialized result -- the caller compares its projection against the ORIGINAL input's own.
    pub fn apply_mutation_inverse(input: &[u8], kind: &str, params: &Json) -> Result<Vec<u8>, String> {
        let reader = Document::load_mem(input).map_err(|error| format!("lopdf could not parse the input: {error}"))?;
        let inverse = inverse_spec(&reader, kind, params)?;
        let mutated = apply_mutation(input, kind, params)?;
        apply_mutation(&mutated, &inverse.str("kind"), inverse.get("params").unwrap_or(&Json::Null))
    }

    /// 🔤️ A spec field that is PRESENT as a string, empty or not. `/Title ()` and an absent
    /// `/Title` are different documents -- this fixture's own `/Info` carries both `/Title ()` and
    /// `/Author ()` -- so an inverse that has to restore an empty metadata value must be able to
    /// ask for one.
    fn present_string(value: &Json, key: &str) -> Option<String> {
        match value.get(key) {
            Some(Json::String(text)) => Some(text.clone()),
            _ => None,
        }
    }

    /// 🔎️ One `/Info` entry of the CURRENT document, resolving the trailer's indirect reference.
    /// Present-and-empty is distinguished from absent, for the reason [`present_string`] gives.
    fn info_entry(document: &Document, key: &[u8]) -> Option<String> {
        let dictionary = match document.trailer.get(b"Info").ok()? {
            Object::Reference(id) => document.get_dictionary(*id).ok()?,
            Object::Dictionary(dictionary) => dictionary,
            _ => return None,
        };
        dictionary.get(key).ok()?.as_str().ok().map(|bytes| String::from_utf8_lossy(bytes).into_owned())
    }

    /// 🪟️ How far the catalog rendering resolves indirect references before it stops. Three is what
    /// the real thesis needs and no more: `/OpenAction → #145 → {/S /GoTo, /D [ref, /Fit]}` and
    /// `/Outlines → #3015 → {/Type /Outlines, /First ref, /Last ref, /Count 6}` both land inside it,
    /// while everything below renders as an opaque marker — so an edit far away in the graph can
    /// never register here as a change to the catalog.
    const CATALOG_DEPTH: u8 = 3;

    /// 🔎️ One object rendered for the [`object_graph`] surface, with indirect references RESOLVED
    /// inline while `depth` lasts and rendered as `"<indirect object>"` once it runs out. Object
    /// NUMBERS never appear — `semantic-pdf-v1` declares them writer freedom, and the resolved value
    /// is what a conforming reader sees anyway (ISO 32000-1 §7.3.10). A reference that resolves to
    /// nothing renders as `null`, which is precisely what makes `remove-object` observable. `seen`
    /// is the cycle guard: `/Parent` back-pointers make a PDF object graph cyclic by construction.
    fn render_object(document: &Document, object: &Object, depth: u8, seen: &mut Vec<ObjectId>) -> Json {
        match object {
            Object::Null => Json::Null,
            Object::Boolean(value) => Json::Bool(*value),
            Object::Integer(value) => Json::Number(*value as f64),
            Object::Real(value) => Json::Number(*value as f64),
            Object::Name(name) => Json::String(format!("/{}", String::from_utf8_lossy(name))),
            Object::String(bytes, _) => Json::String(String::from_utf8_lossy(bytes).into_owned()),
            Object::Array(items) => Json::Array(items.iter().map(|item| render_object(document, item, depth.saturating_sub(1), seen)).collect()),
            Object::Dictionary(dictionary) => render_dictionary(document, dictionary, depth, seen),
            Object::Stream(stream) => Json::Object(vec![("streamDictionary".to_string(), render_dictionary(document, &stream.dict, depth, seen))]),
            Object::Reference(id) => {
                if depth == 0 || seen.contains(id) {
                    return Json::String("<indirect object>".to_string());
                }
                seen.push(*id);
                let resolved = match document.get_object(*id) {
                    Ok(target) => render_object(document, target, depth - 1, seen),
                    Err(_) => Json::Null,
                };
                seen.pop();
                resolved
            }
        }
    }

    /// 🔤️ A dictionary rendered key-sorted, so dictionary ORDER — writer freedom under
    /// `semantic-pdf-v1` — never reads as a difference.
    fn render_dictionary(document: &Document, dictionary: &Dictionary, depth: u8, seen: &mut Vec<ObjectId>) -> Json {
        let mut entries: Vec<(String, Json)> = dictionary.iter().map(|(key, value)| (String::from_utf8_lossy(key).into_owned(), render_object(document, value, depth.saturating_sub(1), seen))).collect();
        entries.sort_by(|one, other| one.0.cmp(&other.0));
        Json::Object(entries)
    }

    /// 🕸️ The surface the object-graph half of this vocabulary lives on. `insert-object`,
    /// `remove-object`, `set-object-value`, `set-dict-entry`, `remove-dict-entry`,
    /// `set-trailer-entry` and `remove-trailer-entry` — seven of the eighteen declared kinds — never
    /// touch a page, so `document::project_pdf`'s page-and-metadata shape cannot see them at all,
    /// and six of the seven would pass whether or not the mutation ran. This is that gap closed, not
    /// excused.
    ///
    /// Two members, both read out of the bytes by `lopdf` alone:
    ///
    /// * `trailer` — every trailer entry except `Size`, `Prev` and `XRefStm`, which are
    ///   cross-reference bookkeeping the writer recomputes on every save and which
    ///   `semantic-pdf-v1` already calls non-normative. Values render at depth 0, so `/Root` and
    ///   `/Info` show as opaque markers rather than pulling their whole subtree in twice.
    /// * `catalog` — the document catalog, resolved to [`CATALOG_DEPTH`], WITHOUT `/Pages`: the page
    ///   tree is already projected in full by `pageCount` and `pages`, and re-projecting it here
    ///   would make every page edit register twice and make a page reorder churn a surface it has no
    ///   business churning.
    fn object_graph(document: &Document) -> Json {
        let mut trailer: Vec<(String, Json)> = document
            .trailer
            .iter()
            .filter(|(key, _)| !matches!(key.as_slice(), b"Size" | b"Prev" | b"XRefStm"))
            .map(|(key, value)| (String::from_utf8_lossy(key).into_owned(), render_object(document, value, 0, &mut Vec::new())))
            .collect();
        trailer.sort_by(|one, other| one.0.cmp(&other.0));
        let catalog = match document.catalog() {
            Ok(dictionary) => {
                let mut seen: Vec<ObjectId> = Vec::new();
                let mut entries: Vec<(String, Json)> = dictionary.iter().filter(|(key, _)| key.as_slice() != b"Pages").map(|(key, value)| (String::from_utf8_lossy(key).into_owned(), render_object(document, value, CATALOG_DEPTH - 1, &mut seen))).collect();
                entries.sort_by(|one, other| one.0.cmp(&other.0));
                Json::Object(entries)
            }
            Err(error) => Json::String(format!("<no catalog: {error}>")),
        };
        Json::Object(vec![("trailer".to_string(), Json::Object(trailer)), ("catalog".to_string(), catalog)])
    }

    /// 👁️ This subset's own projection: the shared `document::project_pdf` independent-reader
    /// projection, augmented with the two surfaces the `pdf-1-7-base` vocabulary needs and no other
    /// subset does — each page's resolved `/CropBox` and `/Rotate` (normative for
    /// `set-page-crop-box` and `set-page-rotation`), and the [`object_graph`] surface the seven
    /// object/dict/trailer kinds live on. The fleet brief's own "do not edit the shared family
    /// module's existing functions" rule is what makes all three an addition here rather than a
    /// change there.
    pub fn project_pdf_1_7(bytes: &[u8]) -> Result<Json, String> {
        let base = semio_s_plugin_stdio_document_test_oracle::project_pdf(bytes)?;
        let reader = Document::load_mem(bytes).map_err(|error| format!("independent reader could not parse the document: {error}"))?;
        let boxes: Vec<(Json, i64)> = reader
            .get_pages()
            .into_values()
            .map(|page_id| {
                let dictionary = reader.get_dictionary(page_id).ok();
                let crop_box = dictionary
                    .and_then(|dict| dict.get(b"CropBox").ok())
                    .and_then(|value| value.as_array().ok())
                    .map(|items| Json::Array(items.iter().map(|item| Json::Number(item.as_float().unwrap_or(0.0) as f64)).collect()))
                    .unwrap_or(Json::Null);
                let rotate = dictionary.and_then(|dict| dict.get(b"Rotate").ok()).and_then(|value| value.as_i64().ok()).unwrap_or(0);
                (crop_box, rotate)
            })
            .collect();
        let Json::Object(entries) = base else { return Ok(base) };
        let mut augmented: Vec<(String, Json)> = entries
            .into_iter()
            .map(|(key, value)| {
                if key != "pages" {
                    return (key, value);
                }
                let Json::Array(pages) = value else { return (key, value) };
                let merged = pages
                    .into_iter()
                    .enumerate()
                    .map(|(index, page)| match page {
                        Json::Object(mut fields) => {
                            let (crop_box, rotate) = boxes.get(index).cloned().unwrap_or((Json::Null, 0));
                            fields.push(("cropBox".to_string(), crop_box));
                            fields.push(("rotate".to_string(), Json::Number(rotate as f64)));
                            Json::Object(fields)
                        }
                        other => other,
                    })
                    .collect();
                (key, Json::Array(merged))
            })
            .collect();
        augmented.push(("objectGraph".to_string(), object_graph(&reader)));
        Ok(Json::Object(augmented))
    }
}
//#endregion 🔖️Oracles

//#region 🔖️Dispatch
/// 🦠️ Applies one declared mutation kind to a real artifact and returns the re-serialized bytes.
/// An unrecognised kind is an error, never a silent no-op: a mutation that is quietly skipped
/// reports as a passing test.
pub fn oracle_apply_mutation(input: &[u8], spec: &Json) -> Result<Vec<u8>, String> {
    let kind = spec.str("kind");
    let params = spec.get("params").cloned().unwrap_or(Json::Null);
    oracles::apply_mutation(input, &kind, &params)
}

/// ↩️ Applies one declared mutation kind and then its own computed inverse, in sequence, proving
/// the same `apply(inverse(m, base), apply(m, base)) == base` law `PdfMutation::inverse` proves at
/// the Rust-model level, here against the registered reference library instead.
pub fn oracle_apply_mutation_inverse(input: &[u8], spec: &Json) -> Result<Vec<u8>, String> {
    let kind = spec.str("kind");
    let params = spec.get("params").cloned().unwrap_or(Json::Null);
    oracles::apply_mutation_inverse(input, &kind, &params)
}

/// 🔄️ Parses and reserializes through the independent implementation without a fake mutation.
pub fn oracle_round_trip(input: &[u8]) -> Result<Vec<u8>, String> {
    oracles::round_trip(input)
}

/// 👁️ This subset's own semantic projection -- `document::project_pdf` augmented with per-page
/// `/Rotate`. @see [`oracles::project_pdf_1_7`].
pub fn project_pdf_1_7(bytes: &[u8]) -> Result<Json, String> {
    oracles::project_pdf_1_7(bytes)
}

/// 🔒️ Reads actual file encryption independently without exposing reference-library types.
pub fn encryption_present(bytes: &[u8]) -> Result<bool, String> {
    lopdf::Document::load_mem(bytes).map(|document| document.trailer.get(b"Encrypt").is_ok()).map_err(|error| error.to_string())
}




//#endregion 🔖️Dispatch

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

/// 🔢️ Reads native text operand code groups through the independent content parser.
pub fn reference_content_codes(input: &[u8], width: usize) -> Result<Vec<Vec<u32>>, String> {
    if !(1..=4).contains(&width) { return Err("invalid reference codespace width".into()); }
    let content = lopdf::content::Content::decode(input).map_err(|error|error.to_string())?;
    content.operations.iter().filter(|op|op.operator=="Tj").map(|op| {
        let bytes=op.operands.first().ok_or("reference text operand missing")?.as_str().map_err(|error|error.to_string())?;
        if bytes.len()%width!=0 {return Err("reference text operand has incomplete native code".into());}
        Ok(bytes.chunks_exact(width).map(|group|group.iter().fold(0u32,|code,byte|(code<<8)|u32::from(*byte))).collect())
    }).collect()
}

/// 🪪️ Decodes one complete native text operand through the independent PDF grammar and text codec.
pub fn reference_text_operand(input:&[u8])->Result<String,String> {
    let content=lopdf::content::Content::decode(input).map_err(|error|error.to_string())?;
    let operand=content.operations.first().and_then(|operation|operation.operands.first()).ok_or("independent text operand absent")?;
    lopdf::decode_text_string(operand).map_err(|error|error.to_string())
}

/// 🧪️ Reads sampled-function native words' physical stream through the independent reader.
pub fn reference_sampled_function_streams(input:&[u8])->Result<Vec<(u32,Vec<u8>)>,String> {
    let document=lopdf::Document::load_mem(input).map_err(|error|error.to_string())?;
    let mut streams=Vec::new();
    for object in document.objects.values(){
        let Ok(stream)=object.as_stream() else{continue};
        if stream.dict.get(b"FunctionType").ok().and_then(|value|value.as_i64().ok())!=Some(0){continue;}
        let bits=stream.dict.get(b"BitsPerSample").and_then(|value|value.as_i64()).map_err(|error|error.to_string())?;
        let bits=u32::try_from(bits).map_err(|error|error.to_string())?;
        let data=if stream.dict.get(b"Filter").is_ok(){stream.decompressed_content().map_err(|error|error.to_string())?}else{stream.content.clone()};
        streams.push((bits,data));
    }
    Ok(streams)
}

/// 🖼️ Independently reads native image sample streams through lopdf without production PDF APIs.
pub fn reference_image_sample_streams(input:&[u8])->Result<Vec<(u32,Vec<u8>)>,String>{let document=lopdf::Document::load_mem(input).map_err(|error|error.to_string())?;let mut result=Vec::new();for object in document.objects.values(){if let lopdf::Object::Stream(stream)=object{if stream.dict.get(b"Subtype").ok().and_then(|value|value.as_name().ok())==Some(b"Image".as_slice()){let bits=u32::try_from(stream.dict.get(b"BitsPerComponent").map_err(|error|error.to_string())?.as_i64().map_err(|error|error.to_string())?).map_err(|error|error.to_string())?;result.push((bits,stream.get_plain_content().map_err(|error|error.to_string())?));}}}Ok(result)}

/// 🔮️ Resolves every page's declared font and image XObject names through the independent reader, following the page tree's nearest `/Resources`.
pub fn reference_page_resources(input: &[u8]) -> Result<Vec<(Vec<String>, Vec<String>)>, String> {
    use lopdf::{Dictionary, Document, Object};
    let document = Document::load_mem(input).map_err(|error| error.to_string())?;
    let resolve = |object: &Object| -> Option<Object> {
        match object { Object::Reference(id) => document.get_object(*id).ok().cloned(), other => Some(other.clone()) }
    };
    let names = |resources: &Dictionary, key: &[u8], images_only: bool| -> Vec<String> {
        let Some(Object::Dictionary(entries)) = resources.get(key).ok().and_then(&resolve) else { return Vec::new(); };
        let mut names: Vec<String> = entries.iter().filter(|(_, value)| {
            !images_only || matches!(resolve(*value), Some(Object::Stream(stream)) if stream.dict.get(b"Subtype").ok().and_then(|subtype| subtype.as_name().ok()) == Some(b"Image".as_slice()))
        }).map(|(name, _)| String::from_utf8_lossy(name).into_owned()).collect();
        names.sort();
        names
    };
    document.get_pages().into_values().map(|page| {
        let mut node = document.get_dictionary(page).map_err(|error| error.to_string())?;
        for _ in 0..64 {
            if let Some(Object::Dictionary(resources)) = node.get(b"Resources").ok().and_then(&resolve) {
                return Ok((names(&resources, b"Font", false), names(&resources, b"XObject", true)));
            }
            let Some(parent) = node.get(b"Parent").ok().and_then(|parent| parent.as_reference().ok()) else { break; };
            node = document.get_dictionary(parent).map_err(|error| error.to_string())?;
        }
        Ok((Vec::new(), Vec::new()))
    }).collect()
}

/// 🔤️ Lists every page's fonts through the independent native PDF reader: resource name, subtype and the descriptor key that embeds its program (`FontFile`, `FontFile2`, `FontFile3`), following one descendant font.
pub fn reference_page_fonts(input: &[u8]) -> Result<Vec<Vec<(String, String, Option<String>)>>, String> {
    use lopdf::{Document, Object};
    let document = Document::load_mem(input).map_err(|error| error.to_string())?;
    let resolve = |object: &Object| -> Option<Object> {
        match object { Object::Reference(id) => document.get_object(*id).ok().cloned(), other => Some(other.clone()) }
    };
    let name = |object: Option<Object>| object.and_then(|object| object.as_name().ok().map(|name| String::from_utf8_lossy(name).into_owned()));
    let program = |font: &lopdf::Dictionary| -> Option<String> {
        let descendant = font.get(b"DescendantFonts").ok().and_then(&resolve).and_then(|fonts| fonts.as_array().ok().and_then(|items| items.first().cloned())).and_then(|child| resolve(&child));
        let owner = descendant.as_ref().and_then(|child| child.as_dict().ok()).unwrap_or(font);
        let descriptor = owner.get(b"FontDescriptor").ok().and_then(&resolve)?;
        let descriptor = descriptor.as_dict().ok()?;
        ["FontFile", "FontFile2", "FontFile3"].into_iter().find(|key| descriptor.has(key.as_bytes())).map(str::to_owned)
    };
    document.get_pages().into_values().map(|page| {
        let mut node = document.get_dictionary(page).map_err(|error| error.to_string())?;
        for _ in 0..64 {
            if let Some(Object::Dictionary(resources)) = node.get(b"Resources").ok().and_then(&resolve) {
                let Some(Object::Dictionary(fonts)) = resources.get(b"Font").ok().and_then(&resolve) else { return Ok(Vec::new()); };
                return Ok(fonts.iter().map(|(key, value)| {
                    let font = resolve(value).and_then(|font| font.as_dict().ok().cloned()).unwrap_or_default();
                    (String::from_utf8_lossy(key).into_owned(), name(font.get(b"Subtype").ok().cloned()).unwrap_or_default(), program(&font))
                }).collect());
            }
            let Some(parent) = node.get(b"Parent").ok().and_then(|parent| parent.as_reference().ok()) else { break; };
            node = document.get_dictionary(parent).map_err(|error| error.to_string())?;
        }
        Ok(Vec::new())
    }).collect()
}

/// 📄️ Counts pages through the independent native PDF reader.
pub fn reference_page_count(input:&[u8])->Result<usize,String> {Ok(lopdf::Document::load_mem(input).map_err(|error|error.to_string())?.get_pages().len())}

/// 🔓️ Authenticates `password` and extracts every page's text through the independent native PDF reader's own decryption.
pub fn reference_encrypted_page_text(input: &[u8], password: &str) -> Result<Vec<String>, String> {
    let document = lopdf::Document::load_mem_with_options(input, lopdf::LoadOptions::with_password(password))
        .map_err(|error| error.to_string())?;
    if !document.was_encrypted() { return Err("the encrypted PDF could not be authenticated".into()); }
    document.get_pages().keys().map(|number| document.extract_text(&[*number]).map_err(|error| error.to_string())).collect()
}

/// 📎️ Reads decrypted attachment streams through the independent native PDF reader.
pub fn reference_encrypted_attachments(input: &[u8], password: &str) -> Result<Vec<Vec<u8>>, String> {
    let document = lopdf::Document::load_mem_with_options(input, lopdf::LoadOptions::with_password(password)).map_err(|error| error.to_string())?;
    if !document.was_encrypted() { return Err("the encrypted PDF could not be authenticated".into()); }
    document.objects.values().filter_map(|object| object.as_stream().ok())
        .filter(|stream| stream.dict.get(b"Type").ok().and_then(|value| value.as_name().ok()) == Some(b"EmbeddedFile".as_slice()))
        .map(|stream| stream.get_plain_content().map_err(|error| error.to_string())).collect()
}

/// 🌈️ Reads retained ICC stream bodies through the independent native PDF reader.
pub fn reference_profile_streams(input:&[u8])->Result<Vec<Vec<u8>>,String> {
    let document=lopdf::Document::load_mem(input).map_err(|error|error.to_string())?;
    document.objects.values().filter_map(|object|object.as_stream().ok()).filter(|stream|stream.dict.get(b"N").is_ok()).map(|stream|stream.get_plain_content().map_err(|error|error.to_string())).collect()
}

/// 🗜️ Reads every native stream body exactly as the file stores it (still encoded by its declared filters), keyed by object number and generation.
pub fn reference_encoded_stream_bodies(input:&[u8])->Result<Vec<((u32,u16),Vec<u8>)>,String> {
    let document=lopdf::Document::load_mem(input).map_err(|error|error.to_string())?;
    Ok(document.objects.iter().filter_map(|(id,object)|object.as_stream().ok().map(|stream|(*id,stream.content.clone()))).collect())
}

/// 📦️ Reads native stream bodies through the independent PDF filter implementation.
pub fn reference_stream_bodies(input:&[u8])->Result<Vec<Vec<u8>>,String> {
    let document=lopdf::Document::load_mem(input).map_err(|error|error.to_string())?;
    document.objects.values().filter_map(|object|object.as_stream().ok()).map(|stream|stream.get_plain_content().map_err(|error|error.to_string())).collect()
}

/// 🖼️ Counts the inline images (`BI` operations) the independent PDF grammar frames in a content stream and the operators around them; lopdf keeps a `BI` operation's dictionary and data to itself, so framing is what it can vouch for.
pub fn reference_inline_image_operators(input: &[u8]) -> Result<Vec<String>, String> {
    let content = lopdf::content::Content::decode(input).map_err(|error| error.to_string())?;
    Ok(content.operations.into_iter().map(|operation| operation.operator).collect())
}

/// 📄️ Reads each native page's operator spelling through the independent PDF grammar.
pub fn reference_page_operator_names(input:&[u8])->Result<Vec<Vec<String>>,String> {
    let document=lopdf::Document::load_mem(input).map_err(|error|error.to_string())?;
    document.get_pages().values().map(|page|lopdf::content::Content::decode(&document.get_page_content(*page)).map(|content|content.operations.into_iter().map(|operation|operation.operator).collect()).map_err(|error|error.to_string())).collect()
}

fn reference_resolve<'a>(document: &'a lopdf::Document, object: &'a lopdf::Object) -> &'a lopdf::Object {
    object.as_reference().ok().and_then(|id| document.get_object(id).ok()).unwrap_or(object)
}

fn reference_text(object: &lopdf::Object) -> String {
    object.as_name().map(|name| String::from_utf8_lossy(name).into_owned()).or_else(|_| object.as_str().map(|text| String::from_utf8_lossy(text).into_owned())).unwrap_or_default()
}

fn reference_annotation_dictionaries(document: &lopdf::Document) -> Vec<Vec<&lopdf::Dictionary>> {
    document.get_pages().values().map(|page| {
        let page = document.get_dictionary(*page).ok();
        let annots = page.and_then(|page| page.get(b"Annots").ok()).map(|annots| reference_resolve(document, annots));
        annots.and_then(|annots| annots.as_array().ok()).map(|items| items.iter().filter_map(|item| reference_resolve(document, item).as_dict().ok()).collect()).unwrap_or_default()
    }).collect()
}

/// 📌️ Lists each page's annotation subtypes through the independent PDF reader.
pub fn reference_annotation_subtypes(input: &[u8]) -> Result<Vec<Vec<String>>, String> {
    let document = lopdf::Document::load_mem(input).map_err(|error| error.to_string())?;
    Ok(reference_annotation_dictionaries(&document).into_iter().map(|page| page.into_iter().map(|annotation| annotation.get(b"Subtype").map(reference_text).unwrap_or_default()).collect()).collect())
}

/// 📝️ Lists `(field name, value)` of every top-level form field through the independent PDF reader.
pub fn reference_field_values(input: &[u8]) -> Result<Vec<(String, String)>, String> {
    let document = lopdf::Document::load_mem(input).map_err(|error| error.to_string())?;
    let form = document.catalog().map_err(|error| error.to_string())?.get(b"AcroForm").map(|form| reference_resolve(&document, form)).map_err(|error| error.to_string())?;
    let fields = form.as_dict().and_then(|form| form.get(b"Fields")).map(|fields| reference_resolve(&document, fields)).map_err(|error| error.to_string())?;
    Ok(fields.as_array().map_err(|error| error.to_string())?.iter().filter_map(|field| reference_resolve(&document, field).as_dict().ok()).map(|field| (field.get(b"T").map(reference_text).unwrap_or_default(), field.get(b"V").map(reference_text).unwrap_or_default())).collect())
}

/// 🖼️ Lists `(subtype, appearance state, decoded appearance content)` of every widget normal appearance through the independent PDF reader.
pub fn reference_widget_appearances(input: &[u8]) -> Result<Vec<(String, String)>, String> {
    let document = lopdf::Document::load_mem(input).map_err(|error| error.to_string())?;
    let mut found = Vec::new();
    for annotation in reference_annotation_dictionaries(&document).into_iter().flatten() {
        let Ok(normal) = annotation.get(b"AP").map(|ap| reference_resolve(&document, ap)).and_then(|ap| ap.as_dict()).and_then(|ap| ap.get(b"N")).map(|normal| reference_resolve(&document, normal)) else { continue };
        let state = annotation.get(b"AS").map(reference_text).unwrap_or_default();
        match normal {
            lopdf::Object::Stream(stream) => found.push((state, String::from_utf8_lossy(&stream.get_plain_content().unwrap_or_default()).into_owned())),
            lopdf::Object::Dictionary(states) => states.iter().for_each(|(key, value)| {
                if let Ok(stream) = reference_resolve(&document, value).as_stream() {
                    found.push((format!("{}={}", state, String::from_utf8_lossy(key)), String::from_utf8_lossy(&stream.get_plain_content().unwrap_or_default()).into_owned()));
                }
            }),
            _ => {}
        }
    }
    Ok(found)
}

/// 🧭️ The navigation lanes of a document as the independent reader spells them; pages are zero-based indices in page tree order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReferenceNavigation {
    pub outline: Vec<(usize, String, Option<usize>)>,
    pub named: Vec<(String, Option<usize>)>,
    pub labels: Vec<(i64, Option<String>, Option<String>, Option<i64>)>,
    pub open_page: Option<usize>,
    pub catalog_keys: Vec<String>,
    pub annotations: Vec<usize>,
}

/// 🧭️ Reads outlines, named destinations (name tree and catalog dictionary), page labels, the open action, the catalog keys and the per-page annotation count through lopdf.
pub fn reference_navigation(input: &[u8]) -> Result<ReferenceNavigation, String> {
    use lopdf::{Document, Object};
    let document = Document::load_mem(input).map_err(|error| error.to_string())?;
    let pages: Vec<lopdf::ObjectId> = document.get_pages().into_values().collect();
    let resolve = |object: &Object| -> Object { reference_resolve(&document, object).clone() };
    let page_of = |destination: &Object| -> Option<usize> {
        let destination = match resolve(destination) { Object::Dictionary(dict) => resolve(dict.get(b"D").ok()?), other => other };
        let target = destination.as_array().ok()?.first()?.as_reference().ok()?;
        pages.iter().position(|page| *page == target)
    };
    let catalog = document.catalog().map_err(|error| error.to_string())?;
    let mut navigation = ReferenceNavigation { catalog_keys: catalog.iter().map(|(key, _)| String::from_utf8_lossy(key).into_owned()).collect(), ..Default::default() };
    let mut stack: Vec<(Option<Object>, usize)> = catalog.get(b"Outlines").ok().map(&resolve).and_then(|root| root.as_dict().ok().and_then(|root| root.get(b"First").ok().cloned())).map(|first| vec![(Some(first), 0)]).unwrap_or_default();
    while let Some((cursor, depth)) = stack.pop() {
        let Some(item) = cursor.map(|cursor| resolve(&cursor)) else { continue };
        let Ok(item) = item.as_dict() else { continue };
        stack.push((item.get(b"Next").ok().cloned(), depth));
        let title = item.get(b"Title").map(|title| lopdf::decode_text_string(&resolve(title)).unwrap_or_default()).unwrap_or_default();
        let target = item.get(b"Dest").ok().and_then(&page_of).or_else(|| item.get(b"A").ok().map(&resolve).and_then(|action| action.as_dict().ok().and_then(|action| action.get(b"D").ok()).and_then(&page_of)));
        navigation.outline.push((depth + 1, title, target));
        if let Ok(first) = item.get(b"First") { stack.push((Some(first.clone()), depth + 1)); }
    }
    let mut nodes: Vec<Object> = catalog.get(b"Names").ok().map(&resolve).and_then(|names| names.as_dict().ok().and_then(|names| names.get(b"Dests").ok().cloned())).into_iter().collect();
    while let Some(node) = nodes.pop() {
        let Ok(node) = resolve(&node).as_dict().cloned() else { continue };
        if let Ok(kids) = node.get(b"Kids").map(&resolve) { nodes.extend(kids.as_array().cloned().unwrap_or_default().into_iter().rev()); }
        if let Ok(names) = node.get(b"Names").map(&resolve) {
            for pair in names.as_array().cloned().unwrap_or_default().chunks(2) {
                if let [key, value] = pair { navigation.named.push((lopdf::decode_text_string(&resolve(key)).unwrap_or_default(), page_of(value))); }
            }
        }
    }
    if let Ok(dests) = catalog.get(b"Dests").map(&resolve) {
        for (key, value) in dests.as_dict().cloned().unwrap_or_default().iter() { navigation.named.push((String::from_utf8_lossy(key).into_owned(), page_of(value))); }
    }
    if let Ok(labels) = catalog.get(b"PageLabels").map(&resolve) {
        let numbers = labels.as_dict().ok().and_then(|labels| labels.get(b"Nums").ok()).map(&resolve).and_then(|numbers| numbers.as_array().ok().cloned()).unwrap_or_default();
        for pair in numbers.chunks(2) {
            let [Object::Integer(start), label] = pair else { continue };
            let label = resolve(label);
            let label = label.as_dict().ok();
            let style = label.and_then(|label| label.get(b"S").ok()).map(reference_text);
            let prefix = label.and_then(|label| label.get(b"P").ok()).map(|prefix| lopdf::decode_text_string(&resolve(prefix)).unwrap_or_default());
            navigation.labels.push((*start, style, prefix, label.and_then(|label| label.get(b"St").ok()).and_then(|start| start.as_i64().ok())));
        }
    }
    navigation.open_page = catalog.get(b"OpenAction").ok().and_then(&page_of);
    navigation.annotations = reference_annotation_dictionaries(&document).iter().map(Vec::len).collect();
    Ok(navigation)
}

/// 🔗️ Parses one reference document and returns a query for all indirect objects reachable from each supplied set of seeds.
pub fn reference_reachability(input: &[u8]) -> Result<impl Fn(&[(u32, u16)]) -> std::collections::BTreeSet<(u32, u16)> + 'static, String> {
    use lopdf::Object;
    fn references(object: &Object, found: &mut Vec<(u32, u16)>) {
        match object {
            Object::Reference(id) => found.push(*id),
            Object::Array(items) => items.iter().for_each(|item| references(item, found)),
            Object::Dictionary(entries) => entries.iter().for_each(|(_, value)| references(value, found)),
            Object::Stream(stream) => stream.dict.iter().for_each(|(_, value)| references(value, found)),
            _ => {}
        }
    }
    let document = lopdf::Document::load_mem(input).map_err(|error| error.to_string())?;
    Ok(move |seeds: &[(u32, u16)]| {
        let mut reached: std::collections::BTreeSet<(u32, u16)> = seeds.iter().copied().collect();
        let mut pending: Vec<(u32, u16)> = reached.iter().copied().collect();
        while let Some(id) = pending.pop() {
            let Ok(object) = document.get_object(id) else { continue };
            let mut found = Vec::new();
            references(object, &mut found);
            for next in found { if reached.insert(next) { pending.push(next); } }
        }
        reached
    })
}

/// 🧬️ The image and form XObject objects the independent reader reaches from the pages: through page resources, nested form resources, tiling pattern resources and the appearance streams of annotations; object numbers, ascending.
pub fn reference_reachable_xobjects(input: &[u8]) -> Result<(Vec<u32>, Vec<u32>), String> {
    use lopdf::{Dictionary, Document, Object};
    fn visit(document: &Document, resources: &Dictionary, images: &mut std::collections::BTreeSet<u32>, forms: &mut std::collections::BTreeSet<u32>, seen: &mut std::collections::BTreeSet<u32>) {
        let category = |key: &[u8]| -> Vec<Object> {
            match resources.get(key).map(|value| reference_resolve(document, value)) {
                Ok(Object::Dictionary(entries)) => entries.iter().map(|(_, value)| value.clone()).collect(),
                _ => Vec::new(),
            }
        };
        for entry in category(b"XObject").into_iter().chain(category(b"Pattern")) {
            let Ok(id) = entry.as_reference() else { continue };
            let Ok(Object::Stream(stream)) = document.get_object(id) else { continue };
            if !seen.insert(id.0) { continue; }
            let subtype = stream.dict.get(b"Subtype").ok().and_then(|subtype| subtype.as_name().ok());
            match subtype {
                Some(b"Image") => {
                    images.insert(id.0);
                    for key in [b"SMask".as_slice(), b"Mask".as_slice()] {
                        if let Some(mask) = stream.dict.get(key).ok().and_then(|mask| mask.as_reference().ok()) {
                            if matches!(document.get_object(mask), Ok(Object::Stream(_))) { images.insert(mask.0); }
                        }
                    }
                }
                Some(b"Form") => {
                    forms.insert(id.0);
                    if let Ok(Object::Dictionary(inner)) = stream.dict.get(b"Resources").map(|value| reference_resolve(document, value)) { visit(document, inner, images, forms, seen); }
                }
                _ if stream.dict.get(b"PatternType").ok().and_then(|kind| kind.as_i64().ok()) == Some(1) => {
                    if let Ok(Object::Dictionary(inner)) = stream.dict.get(b"Resources").map(|value| reference_resolve(document, value)) { visit(document, inner, images, forms, seen); }
                }
                _ => {}
            }
        }
    }
    let document = Document::load_mem(input).map_err(|error| error.to_string())?;
    let (mut images, mut forms, mut seen) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for page in document.get_pages().into_values() {
        let mut node = document.get_dictionary(page).map_err(|error| error.to_string())?;
        for _ in 0..64 {
            if let Ok(Object::Dictionary(resources)) = node.get(b"Resources").map(|value| reference_resolve(&document, value)) { visit(&document, resources, &mut images, &mut forms, &mut seen); break; }
            let Some(parent) = node.get(b"Parent").ok().and_then(|parent| parent.as_reference().ok()) else { break; };
            node = document.get_dictionary(parent).map_err(|error| error.to_string())?;
        }
    }
    for annotation in reference_annotation_dictionaries(&document).into_iter().flatten() {
        let Ok(Object::Dictionary(appearance)) = annotation.get(b"AP").map(|ap| reference_resolve(&document, ap)) else { continue };
        for (_, entry) in appearance.iter() {
            let states: Vec<Object> = match reference_resolve(&document, entry) {
                Object::Dictionary(states) => states.iter().map(|(_, state)| state.clone()).collect(),
                _ => vec![entry.clone()],
            };
            for state in states {
                let Ok(id) = state.as_reference() else { continue };
                let Ok(Object::Stream(stream)) = document.get_object(id) else { continue };
                if !seen.insert(id.0) { continue; }
                forms.insert(id.0);
                if let Ok(Object::Dictionary(inner)) = stream.dict.get(b"Resources").map(|value| reference_resolve(&document, value)) { visit(&document, inner, &mut images, &mut forms, &mut seen); }
            }
        }
    }
    Ok((images.into_iter().collect(), forms.into_iter().collect()))
}

/// 🎨️ The resource names every page declares under `key` (`ColorSpace`, `Shading`, `Pattern`) through the independent reader, following the page tree's nearest `/Resources`; names ascending.
pub fn reference_page_resource_names(input: &[u8], key: &str) -> Result<Vec<Vec<String>>, String> {
    use lopdf::{Document, Object};
    let document = Document::load_mem(input).map_err(|error| error.to_string())?;
    document.get_pages().into_values().map(|page| {
        let mut node = document.get_dictionary(page).map_err(|error| error.to_string())?;
        for _ in 0..64 {
            if let Ok(Object::Dictionary(resources)) = node.get(b"Resources").map(|value| reference_resolve(&document, value)) {
                let mut names: Vec<String> = match resources.get(key.as_bytes()).map(|value| reference_resolve(&document, value)) {
                    Ok(Object::Dictionary(entries)) => entries.iter().map(|(name, _)| String::from_utf8_lossy(name).into_owned()).collect(),
                    _ => Vec::new(),
                };
                names.sort();
                return Ok(names);
            }
            let Some(parent) = node.get(b"Parent").ok().and_then(|parent| parent.as_reference().ok()) else { break; };
            node = document.get_dictionary(parent).map_err(|error| error.to_string())?;
        }
        Ok(Vec::new())
    }).collect()
}

/// 📝️ One interactive form field as the independent reader spells it: partial name, inherited field type, the widgets it stands for (itself when it is a widget, plus every widget-only kid) and its field kids.
#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceField {
    pub name: String,
    pub field_type: Option<String>,
    pub widgets: usize,
    pub children: Vec<ReferenceField>,
}

/// 📝️ Reads the `/AcroForm` field tree through lopdf, and the number of widget annotations every page carries.
pub fn reference_form_fields(input: &[u8]) -> Result<(Vec<ReferenceField>, Vec<usize>), String> {
    use lopdf::{Dictionary, Document, Object};
    fn walk(document: &Document, object: &Object, inherited: Option<String>, depth: usize) -> Option<ReferenceField> {
        if depth > 32 { return None; }
        let field = reference_resolve(document, object).as_dict().ok()?;
        let field_type = field.get(b"FT").ok().map(reference_text).or(inherited);
        let subtype_widget = |dict: &Dictionary| dict.get(b"Subtype").ok().map(reference_text).as_deref() == Some("Widget");
        let mut widgets = usize::from(subtype_widget(field));
        let mut children = Vec::new();
        let kids = field.get(b"Kids").map(|kids| reference_resolve(document, kids)).ok().and_then(|kids| kids.as_array().ok().cloned()).unwrap_or_default();
        for kid in &kids {
            let Ok(dict) = reference_resolve(document, kid).as_dict() else { continue };
            if !dict.has(b"T") && subtype_widget(dict) { widgets += 1; } else if let Some(child) = walk(document, kid, field_type.clone(), depth + 1) { children.push(child); }
        }
        Some(ReferenceField { name: field.get(b"T").map(reference_text).unwrap_or_default(), field_type, widgets, children })
    }
    let document = Document::load_mem(input).map_err(|error| error.to_string())?;
    let catalog = document.catalog().map_err(|error| error.to_string())?;
    let widgets = reference_annotation_dictionaries(&document).into_iter().map(|page| page.into_iter().filter(|annotation| annotation.get(b"Subtype").map(reference_text).is_ok_and(|text| text == "Widget")).count()).collect();
    let Ok(Object::Dictionary(form)) = catalog.get(b"AcroForm").map(|form| reference_resolve(&document, form)) else { return Ok((Vec::new(), widgets)); };
    let fields = form.get(b"Fields").map(|fields| reference_resolve(&document, fields)).ok().and_then(|fields| fields.as_array().ok().cloned()).unwrap_or_default();
    Ok((fields.iter().filter_map(|field| walk(&document, field, None, 0)).collect(), widgets))
}
