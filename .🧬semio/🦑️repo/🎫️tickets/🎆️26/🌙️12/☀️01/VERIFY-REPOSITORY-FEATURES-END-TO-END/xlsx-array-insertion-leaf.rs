/// 📦 Owns the pre-admitted components of one new worksheet row.
pub struct ArrayInsertionRow {
    pub name: String,
    pub reference: XmlAttr,
    pub attrs: Vec<XmlAttr>,
    pub children: Vec<XmlNode>,
}

/// 🧮 Owns the finished anchor and the vectors used by the sparse insertion leaf.
pub struct ArrayInsertionParts {
    pub anchor: Option<XmlNode>,
    pub row: Option<ArrayInsertionRow>,
    pub added: Vec<XmlChildAdded>,
}

/// 📍 Retains one verified insertion slot without scanning worksheet children again.
pub struct ArrayInsertionLeaf {
    row_index: Option<usize>,
    index: usize,
    parts: ArrayInsertionParts,
    phase: u8,
}

impl ArrayInsertionLeaf {
    /// 🔐 Consumes a completed vacancy probe and checks supplied allocation capacity.
    pub fn new(row_index: Option<usize>, probe: WorksheetInsertionProbe, row: u32, column: u32, parts: ArrayInsertionParts) -> Result<Self, (String, ArrayInsertionParts)> {
        let valid_row = match (&row_index, &parts.row) {
            (Some(_), None) => true,
            (None, Some(row)) => row.attrs.is_empty() && row.attrs.capacity() >= 1 && row.children.is_empty() && row.children.capacity() >= 1,
            _ => false,
        };
        if !valid_row || parts.anchor.is_none() || !parts.added.is_empty() || parts.added.capacity() < 1 { return Err(("unfunded array insertion parts".into(), parts)); }
        let axis = if row_index.is_some() { WorksheetAxis::Columns(row) } else { WorksheetAxis::Rows };
        let target = if row_index.is_some() { column } else { row };
        let index = match probe.resolve(axis, target) { Ok((index, _)) => index, Err(error) => return Err((error, parts)) };
        Ok(Self { row_index, index, parts, phase: 0 })
    }

    /// ⏭ Moves at most one pre-admitted component and performs no worksheet scan.
    pub fn advance(&mut self, fuel: usize) -> bool {
        if fuel == 0 || self.phase == 3 { return self.phase == 3; }
        if self.row_index.is_some() {
            self.parts.added.push(XmlChildAdded { index: self.index, item: self.parts.anchor.take().expect("anchor") });
            self.phase = 3;
        } else {
            let row = self.parts.row.as_mut().expect("new row");
            match self.phase {
                0 => row.attrs.push(std::mem::replace(&mut row.reference, XmlAttr { name: String::new(), value: String::new() })),
                1 => row.children.push(self.parts.anchor.take().expect("anchor")),
                2 => self.parts.added.push(XmlChildAdded { index: self.index, item: XmlNode::Element { name: std::mem::take(&mut row.name), attrs: std::mem::take(&mut row.attrs), children: std::mem::take(&mut row.children) } }),
                _ => unreachable!(),
            }
            self.phase += 1;
        }
        self.phase == 3
    }

    /// ♻ Recovers the anchor and supplied buffers at every construction prefix.
    pub fn cancel(mut self) -> ArrayInsertionParts {
        if self.row_index.is_some() {
            if self.phase == 3 { self.parts.anchor = Some(self.parts.added.pop().expect("inserted cell").item); }
        } else {
            let row = self.parts.row.as_mut().expect("new row");
            if self.phase >= 3 {
                let XmlNode::Element { name, attrs, children } = self.parts.added.pop().expect("inserted row").item else { unreachable!() };
                row.name = name;
                row.attrs = attrs;
                row.children = children;
            }
            if self.phase >= 2 { self.parts.anchor = row.children.pop(); }
            if self.phase >= 1 { row.reference = row.attrs.pop().expect("row reference"); }
        }
        self.parts
    }

    /// 📤 Transfers the leaf and its existing-row index for separate path wrapping.
    pub fn finish(mut self) -> Result<(Option<usize>, XmlNodeDiff), Self> {
        if self.phase != 3 { return Err(self); }
        let added = std::mem::take(&mut self.parts.added);
        Ok((self.row_index, XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { removed: Vec::new(), modified: Vec::new(), added }) })))
    }
}

