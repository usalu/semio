//! 🔁️ Independent ZIP and quick-xml reference for workbook calculation properties.

use quick_xml::{events::{BytesStart, Event}, reader::Reader, XmlVersion};
use semio_repo_test_host::Json;
use semio_s_plugin_stdio_document_test_oracle::ooxml::{main_part, read_parts, write_parts};

const NAMESPACES: [&str; 2] = ["http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main"];

fn declarations(start: &BytesStart, inherited: &[(String, String)]) -> Result<Vec<(String, String)>, String> {
    let mut scope = inherited.to_vec();
    for attr in start.attributes() {
        let attr = attr.map_err(|error| error.to_string())?;
        let key = attr.key.as_ref().to_string();
        let prefix = if key == "xmlns" { Some("") } else { key.strip_prefix("xmlns:") };
        if let Some(prefix) = prefix {
            let value = attr.normalized_value(XmlVersion::Explicit1_0).map_err(|error| error.to_string())?.to_string();
            scope.retain(|(name, _)| name != prefix);
            scope.push((prefix.to_string(), value));
        }
    }
    Ok(scope)
}

fn expanded(name: &str, scope: &[(String, String)]) -> Result<(String, String), String> {
    let (prefix, local) = name.split_once(':').unwrap_or(("", name));
    let uri = scope.iter().rev().find(|(key, _)| key == prefix).map(|(_, value)| value.clone()).unwrap_or_default();
    if !prefix.is_empty() && uri.is_empty() { return Err("unbound XML prefix".into()); }
    Ok((uri, local.into()))
}

fn escaped(value: &str) -> String { value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

fn markup(node: &Json) -> Result<String, String> {
    Ok(match node.str("kind").as_str() {
        "element" => {
            let name = node.str("name");
            if name.is_empty() { return Err("missing element name".into()); }
            let attrs = node.array("attrs").iter().map(|attr| format!(" {}=\"{}\"", attr.str("name"), escaped(&attr.str("value")))).collect::<String>();
            let children = node.array("children").iter().map(markup).collect::<Result<Vec<_>, _>>()?.concat();
            format!("<{name}{attrs}>{children}</{name}>")
        }
        "text" => escaped(&node.str("text")),
        "cData" => format!("<![CDATA[{}]]>", node.str("text")),
        "comment" => format!("<!--{}-->", node.str("text")),
        "processingInstruction" => format!("<?{} {}?>", node.str("target"), node.str("data")),
        _ => return Err("invalid XML node".into()),
    })
}

struct Child { start: usize, end: usize, name: Option<(String, String)> }

fn children(text: &str) -> Result<(String, Vec<(String, String)>, Vec<Child>, usize), String> {
    let mut reader = Reader::from_str(text);
    let mut depth = 0usize;
    let mut root_scope = Vec::new();
    let mut root_ns = String::new();
    let mut entries: Vec<Child> = Vec::new();
    let mut end = 0;
    loop {
        let start = reader.buffer_position() as usize;
        let event = reader.read_event().map_err(|error| error.to_string())?;
        let after = reader.buffer_position() as usize;
        match event {
            Event::Start(node) => {
                if depth == 0 {
                    root_scope = declarations(&node, &[])?;
                    let (uri, name) = expanded(&node.name().as_ref().to_string(), &root_scope)?;
                    if name != "workbook" || !NAMESPACES.contains(&uri.as_str()) { return Err("invalid workbook element".into()); }
                    root_ns = uri;
                } else if depth == 1 {
                    let name = expanded(&node.name().as_ref().to_string(), &declarations(&node, &root_scope)?)?;
                    entries.push(Child { start, end: after, name: Some(name) });
                }
                depth += 1;
            }
            Event::Empty(node) if depth == 1 => {
                let name = expanded(&node.name().as_ref().to_string(), &declarations(&node, &root_scope)?)?;
                entries.push(Child { start, end: after, name: Some(name) });
            }
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                if depth == 1 { entries.last_mut().ok_or("missing child")?.end = after; }
                if depth == 0 { end = start; }
            }
            Event::Eof => break,
            Event::Text(_) | Event::CData(_) | Event::Comment(_) | Event::PI(_) if depth == 1 => entries.push(Child { start, end: after, name: None }),
            _ => {}
        }
    }
    if root_ns.is_empty() || end == 0 { return Err("missing workbook element".into()); }
    Ok((root_ns, root_scope, entries, end))
}

pub fn apply(input: &[u8], params: &Json) -> Result<Vec<u8>, String> {
    let mut parts = read_parts(input)?;
    let path = params.str("partPath");
    if main_part(&parts)? != path { return Err("calculation properties require the workbook part".into()); }
    let part = parts.iter_mut().find(|(name, _)| name == &path).ok_or("missing workbook part")?;
    let text = std::str::from_utf8(&part.1).map_err(|error| error.to_string())?;
    let (uri, scope, nodes, end) = children(text)?;
    let existing: Vec<_> = nodes.iter().enumerate().filter(|(_, child)| child.name.as_ref().is_some_and(|(ns, local)| *ns == uri && local == "calcPr")).collect();
    if existing.len() > 1 { return Err("duplicate workbook calculation properties".into()); }
    let node = params.get("node").filter(|value| !matches!(value, Json::Null));
    let replacement = if let Some(node) = node {
        if node.str("kind") != "element" { return Err("expected a workbook calculation properties element".into()); }
        let mut node_scope = scope.clone();
        for attr in node.array("attrs") {
            let name = attr.str("name");
            let prefix = if name == "xmlns" { Some("") } else { name.strip_prefix("xmlns:") };
            if let Some(prefix) = prefix { node_scope.retain(|(key, _)| key != prefix); node_scope.push((prefix.into(), attr.str("value"))); }
        }
        if expanded(&node.str("name"), &node_scope)? != (uri.clone(), "calcPr".into()) { return Err("expected a workbook calculation properties element".into()); }
        markup(node)?
    } else { String::new() };
    let (start, stop) = if let Some((_, child)) = existing.first() { (child.start, child.end) } else if node.is_some() {
        let default = nodes.iter().position(|child| child.name.as_ref().is_some_and(|(ns, local)| *ns == uri && matches!(local.as_str(), "oleSize" | "customWorkbookViews" | "pivotCaches" | "smartTagPr" | "smartTagTypes" | "webPublishing" | "fileRecoveryPr" | "webPublishObjects" | "extLst"))).unwrap_or(nodes.len());
        let index = match params.get("index") { Some(Json::Number(n)) if *n >= 0.0 && n.fract() == 0.0 => *n as usize, None | Some(Json::Null) => default, _ => return Err("invalid index".into()) };
        if index > nodes.len() { return Err("position is out of bounds".into()); }
        let at = nodes.get(index).map_or(end, |child| child.start);
        (at, at)
    } else { (end, end) };
    part.1 = format!("{}{}{}", &text[..start], replacement, &text[stop..]).into_bytes();
    write_parts(&parts)
}

pub fn undo(original: &[u8], mutated: &[u8], params: &Json) -> Result<Vec<u8>, String> {
    let before = read_parts(original)?;
    let mut after = read_parts(mutated)?;
    let path = params.str("partPath");
    if main_part(&before)? != path || main_part(&after)? != path { return Err("calculation properties require the workbook part".into()); }
    let original = std::str::from_utf8(&before.iter().find(|(name, _)| name == &path).ok_or("missing workbook part")?.1).map_err(|error| error.to_string())?;
    let (old_uri, _, old_children, _) = children(original)?;
    let previous: Vec<_> = old_children.iter().enumerate().filter(|(_, child)| child.name.as_ref().is_some_and(|(ns, local)| *ns == old_uri && local == "calcPr")).collect();
    if previous.len() > 1 { return Err("duplicate workbook calculation properties".into()); }
    let part = after.iter_mut().find(|(name, _)| name == &path).ok_or("missing workbook part")?;
    let current = std::str::from_utf8(&part.1).map_err(|error| error.to_string())?;
    let (uri, _, nodes, end) = children(current)?;
    if uri != old_uri { return Err("workbook namespace changed".into()); }
    let present: Vec<_> = nodes.iter().filter(|child| child.name.as_ref().is_some_and(|(ns, local)| *ns == uri && local == "calcPr")).collect();
    if present.len() > 1 { return Err("duplicate workbook calculation properties".into()); }
    let replacement = previous.first().map_or("", |(_, child)| &original[child.start..child.end]);
    let (start, stop) = if let Some(child) = present.first() { (child.start, child.end) } else if let Some((index, _)) = previous.first() {
        let at = nodes.get(*index).map_or(end, |child| child.start);
        (at, at)
    } else { (end, end) };
    part.1 = format!("{}{}{}", &current[..start], replacement, &current[stop..]).into_bytes();
    write_parts(&after)
}
