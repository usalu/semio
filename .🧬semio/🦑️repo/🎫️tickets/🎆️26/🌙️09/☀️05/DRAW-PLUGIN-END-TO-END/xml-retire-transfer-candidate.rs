// Ticket-local extension to be included inside the cursor module.
pub enum CursorRetireRecord {
    Source(String),
    PendingComment(String),
    PendingText(String),
    Node(XmlNode),
    Attribute(XmlAttr),
    ElementName(String),
    ChildBuffer(Vec<XmlNode>),
    AttributeBuffer(Vec<XmlAttr>),
    OpenBuffer(Vec<OpenElement>),
    NodeBuffer(Vec<XmlNode>),
    Declaration(XmlDeclaration),
    Doctype(XmlDoctype),
}
pub enum CursorRetireStep { Pending, Record(CursorRetireRecord), Complete }
impl XmlDocumentCursor {
    pub fn retire_one(&mut self, grant: usize) -> CursorRetireStep {
        if grant == 0 { return CursorRetireStep::Pending; }
        self.phase = Phase::Done;
        if let Some(comment) = self.comment.take() { return CursorRetireStep::Record(CursorRetireRecord::PendingComment(comment.text)); }
        if let Some(text) = self.content_text.take() { return CursorRetireStep::Record(CursorRetireRecord::PendingText(text.text)); }
        if let Some(node) = self.root.take() { return CursorRetireStep::Record(CursorRetireRecord::Node(node)); }
        if let Some(node) = self.prolog.pop() { return CursorRetireStep::Record(CursorRetireRecord::Node(node)); }
        if let Some(node) = self.epilog.pop() { return CursorRetireStep::Record(CursorRetireRecord::Node(node)); }
        if let Some(open) = self.open.last_mut() {
            if let Some(node) = open.children.pop() { return CursorRetireStep::Record(CursorRetireRecord::Node(node)); }
            if let Some(attr) = open.attrs.pop() { return CursorRetireStep::Record(CursorRetireRecord::Attribute(attr)); }
            if open.children.capacity() != 0 { return CursorRetireStep::Record(CursorRetireRecord::ChildBuffer(std::mem::take(&mut open.children))); }
            if open.attrs.capacity() != 0 { return CursorRetireStep::Record(CursorRetireRecord::AttributeBuffer(std::mem::take(&mut open.attrs))); }
            let frame = self.open.pop().expect("open frame exists");
            return CursorRetireStep::Record(CursorRetireRecord::ElementName(frame.name));
        }
        if self.open.capacity() != 0 { return CursorRetireStep::Record(CursorRetireRecord::OpenBuffer(std::mem::take(&mut self.open))); }
        if self.prolog.capacity() != 0 { return CursorRetireStep::Record(CursorRetireRecord::NodeBuffer(std::mem::take(&mut self.prolog))); }
        if self.epilog.capacity() != 0 { return CursorRetireStep::Record(CursorRetireRecord::NodeBuffer(std::mem::take(&mut self.epilog))); }
        if let Some(value) = self.declaration.take() { return CursorRetireStep::Record(CursorRetireRecord::Declaration(value)); }
        if let Some(value) = self.doctype.take() { return CursorRetireStep::Record(CursorRetireRecord::Doctype(value)); }
        if self.text.capacity() != 0 { return CursorRetireStep::Record(CursorRetireRecord::Source(std::mem::take(&mut self.text))); }
        CursorRetireStep::Complete
    }
}
