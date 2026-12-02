/// 🧮 Owns pre-admitted XML parts for one uncached array-formula anchor.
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

/// 🧵 Moves one pre-admitted component per turn into the canonical new-cell shape.
pub struct ArrayAnchorCursor {
    parts: ArrayAnchorParts,
    phase: u8,
}

impl ArrayAnchorCursor {
    /// 📦 Requires empty vectors with capacity admitted by the caller before construction.
    pub fn new(parts: ArrayAnchorParts) -> Result<Self, ArrayAnchorParts> {
        if !parts.cell_attrs.is_empty() || parts.cell_attrs.capacity() < 1 ||
            !parts.formula_attrs.is_empty() || parts.formula_attrs.capacity() < 2 ||
            !parts.formula_children.is_empty() || parts.formula_children.capacity() < 1 ||
            !parts.cell_children.is_empty() || parts.cell_children.capacity() < 1 { return Err(parts); }
        Ok(Self { parts, phase: 0 })
    }

    /// ⏭ Moves at most one component; expression transfer does not copy its bytes.
    pub fn advance(&mut self, fuel: usize) -> bool {
        if fuel == 0 || self.phase == 5 { return self.phase == 5; }
        match self.phase {
            0 => self.parts.cell_attrs.push(std::mem::replace(&mut self.parts.reference, XmlAttr { name: String::new(), value: String::new() })),
            1 => self.parts.formula_attrs.push(std::mem::replace(&mut self.parts.array_type, XmlAttr { name: String::new(), value: String::new() })),
            2 => self.parts.formula_attrs.push(std::mem::replace(&mut self.parts.array_ref, XmlAttr { name: String::new(), value: String::new() })),
            3 => self.parts.formula_children.push(XmlNode::Text { text: std::mem::take(&mut self.parts.expression) }),
            4 => self.parts.cell_children.push(XmlNode::Element { name: std::mem::take(&mut self.parts.formula_name), attrs: std::mem::take(&mut self.parts.formula_attrs), children: std::mem::take(&mut self.parts.formula_children) }),
            _ => unreachable!(),
        }
        self.phase += 1;
        self.phase == 5
    }

    /// ♻ Recovers every input and allocation without copying when construction is cancelled.
    pub fn cancel(mut self) -> ArrayAnchorParts {
        if self.phase >= 5 {
            let Some(XmlNode::Element { name, attrs, children }) = self.parts.cell_children.pop() else { unreachable!() };
            self.parts.formula_name = name;
            self.parts.formula_attrs = attrs;
            self.parts.formula_children = children;
        }
        if self.phase >= 4 {
            let Some(XmlNode::Text { text }) = self.parts.formula_children.pop() else { unreachable!() };
            self.parts.expression = text;
        }
        if self.phase >= 3 { self.parts.array_ref = self.parts.formula_attrs.pop().expect("array ref"); }
        if self.phase >= 2 { self.parts.array_type = self.parts.formula_attrs.pop().expect("array type"); }
        if self.phase >= 1 { self.parts.reference = self.parts.cell_attrs.pop().expect("cell reference"); }
        self.parts
    }

    /// 📤 Transfers the completed canonical cell without copying owned content.
    pub fn finish(mut self) -> Result<XmlNode, Self> {
        if self.phase != 5 { return Err(self); }
        Ok(XmlNode::Element { name: std::mem::take(&mut self.parts.cell_name), attrs: std::mem::take(&mut self.parts.cell_attrs), children: std::mem::take(&mut self.parts.cell_children) })
    }
}

