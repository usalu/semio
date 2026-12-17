//! 🌳️ Incremental ownership transfer from an XML document to SVG nodes.
use std::collections::VecDeque;
use crate::schema::snapshot::{PathCommand, SvgAttr, SvgAttributeValue, SvgDocument, SvgNode};
use super::super::attributes::PathDataCursor;
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlDocument, XmlNode};

struct PendingPath { name: String, text: String, cursor: PathDataCursor, commands: Vec<PathCommand> }

struct Element {
    name: String,
    attrs: VecDeque<XmlAttr>,
    bound_attrs: Vec<SvgAttr>,
    children: VecDeque<XmlNode>,
    bound_children: Vec<SvgNode>,
}

/// 🌳️ Owns both sides of a resumable SVG tree transfer.
pub struct SvgTreeBinding {
    native: XmlDocument,
    output: SvgDocument,
    stack: Vec<Element>,
    current: Option<XmlNode>,
    path: Option<PendingPath>,
    lane: u8,
    reverse: usize,
    done: bool,
}
impl SvgTreeBinding {
    /// 🌱️ Adopts the parsed document without copying its trees.
    pub fn new(mut native: XmlDocument) -> Self {
        let output = SvgDocument { declaration: native.declaration.take(), doctype: native.doctype.take(), ..Default::default() };
        Self { native, output, stack: Vec::new(), current: None, path: None, lane: 0, reverse: 0, done: false }
    }
    /// ➡️ Advances at most the specified number of tree or attribute operations.
    pub fn advance(&mut self, budget: usize) -> Result<bool, String> {
        if budget == 0 { return Err("SVG binding requires a positive work budget".into()); }
        for _ in 0..budget {
            if self.done { break; }
            self.step()?;
        }
        Ok(self.done)
    }
    fn emit(&mut self, node: SvgNode) {
        if let Some(parent) = self.stack.last_mut() { parent.bound_children.push(node); }
        else { match self.lane { 0 => self.output.prolog.push(node), 1 => self.output.root = Some(node), 2 => self.output.epilog.push(node), _ => unreachable!() } }
    }
    fn step(&mut self) -> Result<(), String> {
        if let Some(node) = self.current.take() {
            match node {
                XmlNode::Element { name, attrs, children } => self.stack.push(Element { name, attrs: attrs.into(), bound_attrs: Vec::new(), children: children.into(), bound_children: Vec::new() }),
                XmlNode::Text { text } => self.emit(SvgNode::Text { text }),
                XmlNode::CData { text } => self.emit(SvgNode::CData { text }),
                XmlNode::Comment { text } => self.emit(SvgNode::Comment { text }),
                XmlNode::ProcessingInstruction { target, data } => self.emit(SvgNode::ProcessingInstruction { target, data }),
            }
            return Ok(());
        }
        if let Some(path) = self.path.as_mut() {
            if let Some(command) = path.cursor.next(&path.text)? { path.commands.push(command); }
            else {
                let path = self.path.take().unwrap();
                self.stack.last_mut().unwrap().bound_attrs.push(SvgAttr { name: path.name, value: SvgAttributeValue::PathData(path.commands) });
            }
            return Ok(());
        }
        if let Some(frame) = self.stack.last_mut() {
            if let Some(attr) = frame.attrs.pop_front() {
                if attr.name == "d" {
                    self.path = Some(PendingPath { name: attr.name, text: attr.value, cursor: PathDataCursor::default(), commands: Vec::new() });
                } else {
                    let value = super::super::attributes::bind_svg_attribute(&attr.name, &attr.value)?;
                    frame.bound_attrs.push(SvgAttr { name: attr.name, value });
                }
            } else if let Some(child) = frame.children.pop_front() {
                self.current = Some(child);
            } else {
                let frame = self.stack.pop().unwrap();
                self.emit(SvgNode::Element { name: frame.name, attrs: frame.bound_attrs, children: frame.bound_children });
            }
            return Ok(());
        }
        match self.lane {
            0 => if let Some(node) = self.native.prolog.pop() { self.current = Some(node); } else { self.lane = 1; },
            1 => if let Some(node) = self.native.root.take() { self.current = Some(node); } else { self.lane = 2; },
            2 => if let Some(node) = self.native.epilog.pop() { self.current = Some(node); } else { self.lane = 3; },
            3 | 4 => {
                let nodes = if self.lane == 3 { &mut self.output.prolog } else { &mut self.output.epilog };
                if self.reverse < nodes.len() / 2 {
                    let end = nodes.len() - 1 - self.reverse;
                    nodes.swap(self.reverse, end);
                    self.reverse += 1;
                } else { self.reverse = 0; self.lane += 1; }
            }
            _ => {
                match &self.output.root {
                    Some(SvgNode::Element { name, .. }) if name == "svg" || name.ends_with(":svg") => {},
                    Some(SvgNode::Element { .. }) => return Err("root element must be svg".into()),
                    _ => return Err("svg document requires root element".into()),
                }
                self.done = true;
            }
        }
        Ok(())
    }
    /// 📦️ Publishes the fully bound document exactly once.
    pub fn take(&mut self) -> Result<SvgDocument, String> {
        if !self.done { return Err("SVG binding is not ready".into()); }
        self.done = false;
        self.lane = 6;
        Ok(std::mem::take(&mut self.output))
    }
}
impl Drop for SvgTreeBinding {
    fn drop(&mut self) {
        if let Some(node) = self.current.take() { self.native.prolog.push(node); }
        for mut frame in self.stack.drain(..) {
            self.native.prolog.extend(frame.children.drain(..));
            self.output.prolog.append(&mut frame.bound_children);
        }
        semio_s_artifact_stdio_xml::schema::snapshot::ownership::retire_xml_document(std::mem::take(&mut self.native));
        crate::schema::snapshot::retire_svg_document(std::mem::take(&mut self.output));
    }
}
