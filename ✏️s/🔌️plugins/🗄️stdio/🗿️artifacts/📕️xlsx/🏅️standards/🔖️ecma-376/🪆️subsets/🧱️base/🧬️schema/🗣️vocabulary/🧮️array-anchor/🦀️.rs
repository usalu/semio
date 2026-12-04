//! 🧮 Bounded construction of an uncached array-formula anchor.
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};

/// 📦 Original pre-admitted fields and empty vector storage for one anchor.
#[derive(semio_framework_value::RetireOwned)]
pub struct ArrayAnchorParts {
    pub cell_name: String,
    pub formula_name: String,
    pub reference: XmlAttr,
    pub array_type: XmlAttr,
    pub array_ref: XmlAttr,
    pub expression: String,
    pub cell_attrs: Vec<XmlAttr>,
    pub formula_attrs: Vec<XmlAttr>,
    pub formula_children: Vec<XmlNode>,
    pub cell_children: Vec<XmlNode>,
}

impl ArrayAnchorParts {
    pub(super) fn has_empty_backing(&self) -> bool {
        self.cell_attrs.is_empty() && self.cell_attrs.capacity() >= 1 &&
            self.formula_attrs.is_empty() && self.formula_attrs.capacity() >= 2 &&
            self.formula_children.is_empty() && self.formula_children.capacity() >= 1 &&
            self.cell_children.is_empty() && self.cell_children.capacity() >= 1
    }
}

/// 🧵 Moves one owned component per step and reverses one component per close step.
pub struct ArrayAnchorCursor {
    parts: Option<ArrayAnchorParts>,
    phase: u8,
    closing: bool,
}
impl Drop for ArrayAnchorCursor {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.parts.is_none(), "array anchor requires completion or paid retirement");
    }
}
impl ArrayAnchorCursor {
    /// 📥 Admits exclusively owned, empty storage with capacity for each fixed insertion.
    pub fn new(parts: ArrayAnchorParts) -> Result<Self, ArrayAnchorParts> {
        if !parts.has_empty_backing() { return Err(parts); }
        Ok(Self { parts: Some(parts), phase: 0, closing: false })
    }

    pub(super) fn structural_state(&self) -> Option<(u8, bool)> {
        self.parts.as_ref().map(|_| (self.phase, self.closing))
    }

    /// ⏭️ Moves one component into its canonical location without growing storage.
    pub fn advance(&mut self, fuel: usize) -> Result<bool, &'static str> {
        if self.closing || self.parts.is_none() { return Err("array anchor is closing or transferred"); }
        if fuel == 0 || self.phase == 5 { return Ok(self.phase == 5); }
        let parts = self.parts.as_mut().expect("checked parts");
        match self.phase {
            0 => parts.cell_attrs.push(std::mem::replace(&mut parts.reference, XmlAttr { name: String::new(), value: String::new() })),
            1 => parts.formula_attrs.push(std::mem::replace(&mut parts.array_type, XmlAttr { name: String::new(), value: String::new() })),
            2 => parts.formula_attrs.push(std::mem::replace(&mut parts.array_ref, XmlAttr { name: String::new(), value: String::new() })),
            3 => parts.formula_children.push(XmlNode::Text { text: std::mem::take(&mut parts.expression) }),
            4 => parts.cell_children.push(XmlNode::Element { name: std::mem::take(&mut parts.formula_name), attrs: std::mem::take(&mut parts.formula_attrs), children: std::mem::take(&mut parts.formula_children) }),
            _ => unreachable!(),
        }
        self.phase += 1;
        Ok(self.phase == 5)
    }

    /// 🛑 Starts retirement without discarding any original owned component.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// ♻️ Returns one component to its original owner slot per fueled close step.
    pub fn close_step(&mut self, fuel: usize) -> Result<bool, &'static str> {
        if !self.closing || self.parts.is_none() { return Err("array anchor is not retiring"); }
        if fuel == 0 || self.phase == 0 { return Ok(self.phase == 0); }
        let parts = self.parts.as_mut().expect("checked parts");
        match self.phase {
            5 => {
                let Some(XmlNode::Element { name, attrs, children }) = parts.cell_children.pop() else { unreachable!() };
                parts.formula_name = name; parts.formula_attrs = attrs; parts.formula_children = children;
            }
            4 => {
                let Some(XmlNode::Text { text }) = parts.formula_children.pop() else { unreachable!() };
                parts.expression = text;
            }
            3 => parts.array_ref = parts.formula_attrs.pop().expect("array reference"),
            2 => parts.array_type = parts.formula_attrs.pop().expect("array type"),
            1 => parts.reference = parts.cell_attrs.pop().expect("cell reference"),
            _ => unreachable!(),
        }
        self.phase -= 1;
        Ok(self.phase == 0)
    }

    /// 📤 Transfers recovered parts after retirement has unwound every component.
    pub fn take_parts(&mut self, output: &mut Option<ArrayAnchorParts>) -> Result<bool, &'static str> {
        if !self.closing || self.phase != 0 || self.parts.is_none() || output.is_some() { return Err("array anchor parts are not ready"); }
        *output = self.parts.take();
        Ok(true)
    }

    pub(super) fn restore_finished(&mut self, input: &mut Option<XmlNode>) -> Result<bool, &'static str> {
        if self.closing || self.phase != 5 || self.parts.is_some() {
            return Err("array anchor has not transferred");
        }
        let Some(XmlNode::Element { .. }) = input.as_ref() else { return Err("completed array anchor is missing"); };
        let Some(XmlNode::Element { name, attrs, children }) = input.take() else { unreachable!() };
        let empty = || XmlAttr { name: String::new(), value: String::new() };
        self.parts = Some(ArrayAnchorParts {
            cell_name: name, cell_attrs: attrs, cell_children: children,
            formula_name: String::new(), reference: empty(), array_type: empty(), array_ref: empty(),
            expression: String::new(), formula_attrs: Vec::new(), formula_children: Vec::new(),
        });
        Ok(true)
    }

    /// 📤 Transfers the completed canonical anchor without copying its owned content.
    pub fn finish(&mut self, output: &mut Option<XmlNode>) -> Result<bool, &'static str> {
        if self.closing || self.phase != 5 || self.parts.is_none() || output.is_some() { return Err("array anchor is not complete"); }
        let parts = self.parts.as_mut().expect("checked parts");
        *output = Some(XmlNode::Element { name: std::mem::take(&mut parts.cell_name), attrs: std::mem::take(&mut parts.cell_attrs), children: std::mem::take(&mut parts.cell_children) });
        self.parts = None;
        Ok(true)
    }
}
