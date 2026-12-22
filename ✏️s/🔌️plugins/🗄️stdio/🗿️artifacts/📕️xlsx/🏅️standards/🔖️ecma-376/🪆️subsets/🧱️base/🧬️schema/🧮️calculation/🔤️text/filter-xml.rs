//! 📰️ Bounded local XML path selection.

use super::super::{parse_number, Calc, Eval, Expr, Fail, Val, VALUE};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

fn xpath_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

impl Calc<'_> {
    fn filter_xml_descendants<'a>(&self, node: &'a XmlNode, name: &str, output: &mut Vec<&'a XmlNode>) -> Eval<()> {
        let mut stack = vec![node];
        while let Some(node) = stack.pop() {
            self.spend(1)?;
            if let XmlNode::Element { name: element, children, .. } = node {
                if element == name {
                    if output.iter().any(|existing| std::ptr::eq(*existing, node)) { return Err(Fail::Unsupported); }
                    output.push(node);
                    if output.len() > 1024 { return Err(Fail::Unsupported); }
                }
                stack.extend(children.iter().rev());
            }
        }
        Ok(())
    }

    pub(in super::super) fn filter_xml(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.len() != 2 { return Err(VALUE); }
        let xml = self.argument(home, arguments, 0)?.text();
        let xpath = self.argument(home, arguments, 1)?.text();
        if xml.len() > 32_768 || xpath.len() > 512 || xml.bytes().filter(|b| *b == b'<').count() > 256 { return Err(Fail::Unsupported); }
        self.spend(xml.len().saturating_add(xpath.len()))?;
        if xml.contains("<!DOCTYPE") || xml.contains("<!ENTITY") { return Err(VALUE); }
        if xml.contains("xmlns") { return Err(Fail::Unsupported); }
        let document = xml_document_from_text(&xml).map_err(|_| VALUE)?;
        let root = document.root.as_ref().ok_or(VALUE)?;
        let mut current = vec![root];
        let mut remaining = xpath.as_str();
        let mut first = true;
        let mut attribute = None;
        while !remaining.is_empty() {
            let descendant = remaining.starts_with("//");
            if descendant { remaining = &remaining[2..]; } else if remaining.starts_with('/') { remaining = &remaining[1..]; } else if !first { return Err(Fail::Unsupported); }
            let end = remaining.find('/').unwrap_or(remaining.len());
            let step = &remaining[..end];
            remaining = &remaining[end..];
            if let Some(name) = step.strip_prefix('@') {
                if !remaining.is_empty() || !xpath_name(name) { return Err(Fail::Unsupported); }
                attribute = Some(name); break;
            }
            if !xpath_name(step) { return Err(Fail::Unsupported); }
            let mut next = Vec::new();
            for node in current {
                if descendant {
                    if first { self.filter_xml_descendants(node, step, &mut next)?; }
                    else if let XmlNode::Element { children, .. } = node {
                        for child in children { self.filter_xml_descendants(child, step, &mut next)?; }
                    }
                }
                else if first {
                    if matches!(node, XmlNode::Element { name, .. } if name == step) { next.push(node); }
                } else if let XmlNode::Element { children, .. } = node {
                    for child in children {
                        self.spend(1)?;
                        if matches!(child, XmlNode::Element { name, .. } if name == step) { next.push(child); if next.len() > 1024 { return Err(Fail::Unsupported); } }
                    }
                }
            }
            current = next;
            first = false;
        }
        if first || current.is_empty() { return Err(VALUE); }
        if current.len() != 1 { return Err(Fail::Unsupported); }
        let node = current[0];
        if let Some(name) = attribute {
            let XmlNode::Element { attrs, .. } = node else { return Err(VALUE) };
            let value = &attrs.iter().find(|attr| attr.name == name).ok_or(VALUE)?.value;
            if parse_number(value).is_some() { return Err(Fail::Unsupported); }
            return Ok(Val::Text(value.clone()));
        }
        let mut text = String::new();
        let mut stack = vec![node];
        while let Some(node) = stack.pop() {
            self.spend(1)?;
            match node {
                XmlNode::Element { children, .. } => stack.extend(children.iter().rev()),
                XmlNode::Text { text: part } | XmlNode::CData { text: part } => text.push_str(part),
                _ => {}
            }
        }
        if parse_number(&text).is_some() { return Err(Fail::Unsupported); }
        Ok(Val::Text(text))
    }
}
