//! 🗂️ Query and cursor rules shared by paginated repository path resources.

use super::{HandlerError, ResourceTemplate};
use crate::{sha256_hex, CODE_INVALID_PARAMS};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::LazyLock;

static PROTOCOL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🧬️schema/🗂️path-page.json")).expect("path page schema"));

fn policy() -> &'static Value { &PROTOCOL["definitions"]["Protocol"]["const"] }
fn bound(name: &str) -> usize { policy()[name].as_u64().unwrap() as usize }

/// 🗃️ Supplies the URI template for each paginated repository collection.
pub fn templates() -> impl Iterator<Item = ResourceTemplate> {
    ["files", "folders"].into_iter().map(|kind| ResourceTemplate {
        uri_template: policy()["templates"][kind].as_str().unwrap().into(),
        name: format!("{kind}-page"),
        title: String::new(),
        description: format!("Page of repository {kind}. Directory is relative to the repository root. Pass nextCursor as cursor with the same directory to continue."),
        mime_type: "application/json".into(),
    })
}

/// 📏️ Bounds the JSON body before it is embedded as a JSON-RPC string.
pub fn page_budget(payload_limit: usize) -> usize { bound("maximumBytes").min(payload_limit / 8) }

/// ⛔️ Rejects an invalid path-resource request.
pub fn invalid(message: &str) -> HandlerError {
    HandlerError { code: CODE_INVALID_PARAMS, message: message.into(), data: None }
}

fn valid_path(path: &str) -> bool {
    !path.is_empty() && path.encode_utf16().count() <= bound("maximumPathUnits")
        && path.split('/').all(|part| !matches!(part, "" | "." | "..")
            && !part.contains(['\\', ':']) && !part.chars().any(char::is_control))
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn unhex(bytes: &[u8]) -> Option<u8> { Some(hex_digit(*bytes.first()?)? * 16 + hex_digit(*bytes.get(1)?)?) }

fn decode(value: &str) -> Option<String> {
    let mut output = Vec::new();
    let mut bytes = value.bytes();
    while let Some(byte) = bytes.next() {
        match byte {
            b'%' => output.push(unhex(&[bytes.next()?, bytes.next()?])?),
            b'+' => output.push(b' '),
            _ => output.push(byte),
        }
    }
    String::from_utf8(output).ok()
}

pub(super) fn query_arguments(uri: &str, names: &[&str], message: &str) -> Result<BTreeMap<String, String>, HandlerError> {
    let bad = || invalid(message);
    if uri.contains('#') { return Err(bad()); }
    let (_, query) = uri.split_once('?').unwrap_or((uri, ""));
    let mut arguments = BTreeMap::new();
    if !query.is_empty() {
        for field in query.split('&') {
            let (name, value) = field.split_once('=').ok_or_else(bad)?;
            let name = decode(name).ok_or_else(bad)?;
            let value = decode(value).ok_or_else(bad)?;
            if !names.contains(&name.as_str()) || arguments.insert(name, value).is_some() { return Err(bad()); }
        }
    }
    Ok(arguments)
}

pub(super) fn page_limit(value: Option<&String>, default: usize, maximum: usize) -> Result<usize, HandlerError> {
    value.map_or(Ok(default), |value| {
        value.parse::<usize>().ok().filter(|limit| value.bytes().all(|byte| byte.is_ascii_digit()) && (1..=maximum).contains(limit))
            .ok_or_else(|| invalid("invalid limit"))
    })
}

pub(super) fn cursor_scope(root: &str, collection: &str, scope: &str) -> String {
    sha256_hex(format!("{root}\0{collection}\0{scope}").as_bytes())
}

pub(super) fn read_cursor(scope: &str, cursor: &str, maximum: usize) -> Result<String, HandlerError> {
    let error = || invalid("invalid cursor");
    let token = cursor.strip_prefix("v1.").and_then(|token| token.strip_prefix(scope))
        .and_then(|token| token.strip_prefix('.')).ok_or_else(error)?;
    if token.len() > maximum * 8 || token.len() % 2 != 0
        || !token.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f')) { return Err(error()); }
    let bytes = token.as_bytes().chunks_exact(2).map(unhex).collect::<Option<Vec<_>>>().ok_or_else(error)?;
    String::from_utf8(bytes).map_err(|_| error())
}

pub(super) fn write_cursor(scope: &str, key: &str) -> String {
    let token: String = key.bytes().map(|byte| format!("{byte:02x}")).collect();
    format!("v1.{scope}.{token}")
}

/// 📄️ A page request after URI and cursor validation.
pub struct PathPage {
    pub collection: &'static str,
    pub directory: String,
    pub after: String,
    pub limit: usize,
    scope: String,
}

/// 📄️ One closed file or folder projection.
pub struct PathItem {
    pub id: String,
    pub path: String,
    pub name: String,
    pub kind: String,
    pub extension: Option<String>,
}

impl PathItem {
    fn json(self) -> Value {
        let mut item = json!({"id":self.id,"path":self.path,"name":self.name,"kind":self.kind});
        if let Some(extension) = self.extension { item["extension"] = json!(extension); }
        item
    }

    /// 📜️ Serializes the closed row shared with the fixed inventory resources.
    pub fn write_json(self, output: impl std::io::Write) -> std::io::Result<()> {
        serde_json::to_writer(output, &self.json()).map_err(std::io::Error::from)
    }
}

impl PathPage {
    /// 📥️ Parses one expanded path URI and binds its cursor to the repository and collection scope.
    pub fn parse(uri: &str, root: &str) -> Result<Self, HandlerError> {
        if uri.contains('#') { return Err(invalid("invalid path page query")); }
        let (base, _) = uri.split_once('?').unwrap_or((uri, ""));
        let collection = match base {
            "repo://files/page" => "files",
            "repo://folders/page" => "folders",
            _ => return Err(invalid("invalid path collection")),
        };
        let mut arguments = query_arguments(uri, &["directory", "limit", "cursor"], "invalid path page query")?;
        let directory = arguments.remove("directory").unwrap_or_default();
        if !directory.is_empty() && !valid_path(&directory) { return Err(invalid("invalid directory")); }
        let limit = page_limit(arguments.get("limit"), bound("defaultLimit"), bound("maximumLimit"))?;
        let scope = cursor_scope(root, collection, &directory);
        let mut page = Self { collection, directory, after: String::new(), limit, scope };
        if let Some(cursor) = arguments.remove("cursor") { page.after = page.parse_cursor(&cursor)?; }
        Ok(page)
    }

    fn parse_cursor(&self, cursor: &str) -> Result<String, HandlerError> {
        let error = || invalid("invalid cursor");
        let after = read_cursor(&self.scope, cursor, bound("maximumPathUnits"))?;
        if !valid_path(&after) || (!self.directory.is_empty() && after != self.directory
            && !after.strip_prefix(&self.directory).is_some_and(|tail| tail.starts_with('/'))) { return Err(error()); }
        if self.collection == "files" && after == self.directory { return Err(error()); }
        Ok(after)
    }

    /// 📤️ The opaque cursor for resuming after this returned path.
    pub fn cursor(&self, path: &str) -> String {
        write_cursor(&self.scope, path)
    }

    /// 🧭️ Checks whether a path can be represented in a stable cross-platform page cursor.
    pub fn admits_path(&self, path: &str) -> bool { valid_path(path) }

    /// 📦️ Encodes the largest collected page that fits the response's byte bound.
    pub fn render(&self, items: Vec<PathItem>, budget: usize) -> Result<String, HandlerError> {
        let more = items.len() > self.limit;
        let mut page = json!({"version":1,"directory":self.directory,"items":items.into_iter().take(self.limit).map(PathItem::json).collect::<Vec<_>>()});
        let mut continuation = more;
        loop {
            if continuation {
                let path = page["items"].as_array().and_then(|items| items.last()).and_then(|item| item["path"].as_str())
                    .ok_or_else(|| HandlerError::tool("path page exceeds payload limit"))?;
                page["nextCursor"] = json!(self.cursor(path));
            }
            let text = page.to_string();
            if text.len() <= budget { return Ok(text); }
            if page["items"].as_array_mut().and_then(Vec::pop).is_none() {
                return Err(HandlerError::tool("path page exceeds payload limit"));
            }
            continuation = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_cursor_and_size_bounds_follow_the_path_page_contract() {
        let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🗂️path-page.json")).unwrap();
        for row in fixture["invalid"].as_array().unwrap().iter().filter(|row| !row["uri"].as_str().unwrap().contains("alias") && !row["uri"].as_str().unwrap().contains("missing")) {
            let error = PathPage::parse(row["uri"].as_str().unwrap(), "/fixture").err().unwrap();
            assert_eq!(error.code, CODE_INVALID_PARAMS);
            assert_eq!(error.message, row["message"].as_str().unwrap());
        }
        let query = "repo://files/page?directory=b&limit=1";
        let page = PathPage::parse(query, "/fixture").unwrap();
        let cursor = page.cursor("b/β.rs");
        assert_eq!(PathPage::parse(&format!("{query}&cursor={cursor}"), "/fixture").unwrap().after, "b/β.rs");
        for (uri, root) in [("repo://files/page?directory=a", "/fixture"), ("repo://folders/page?directory=b", "/fixture"), (query, "/other")] {
            assert!(PathPage::parse(&format!("{uri}&cursor={cursor}"), root).is_err());
        }
        let items = || vec![PathItem { id:"x".into(),path:"b/β.rs".into(),name:"β.rs".into(),kind:"source".into(),extension:Some(".rs".into()) },
            PathItem { id:"y".into(),path:"b/z.rs".into(),name:"z.rs".into(),kind:"source".into(),extension:Some(".rs".into()) }];
        let document: Value = serde_json::from_str(&page.render(items(), 4096).unwrap()).unwrap();
        assert_eq!(document["nextCursor"], cursor);
        assert_eq!(document["items"].as_array().unwrap().len(), 1);
        assert!(page.render(items(), 10).is_err());
    }
}
