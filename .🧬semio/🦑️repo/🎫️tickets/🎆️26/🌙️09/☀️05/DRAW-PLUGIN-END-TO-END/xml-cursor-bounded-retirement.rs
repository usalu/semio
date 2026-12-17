use crate::schema::snapshot::XmlRetireVec;

struct XmlOpenElementVector(Vec<OpenElement>);
impl semio_framework_value::retirement::RetireOwned for XmlOpenElementVector {
    type RetirementCursor = <Vec<OpenElement> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::RetireOwned::retirement_seed(self.0) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { <Vec<OpenElement> as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<OpenElement>() }
}

/// 🧺️ Fields of one original open element during bounded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct XmlOpenElementRetirementFields {
    name: String,
    attrs: XmlRetireVec<XmlAttr>,
    children: XmlRetireVec<XmlNode>,
}

impl semio_framework_value::retirement::RetireOwned for OpenElement {
    type RetirementCursor = <XmlOpenElementRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        let Self { name, attrs, children } = self;
        semio_framework_value::retirement::RetireOwned::retirement_seed(XmlOpenElementRetirementFields { name, attrs: XmlRetireVec(attrs), children: XmlRetireVec(children) })
    }
    fn controlled_retirement_supported() -> bool { <XmlOpenElementRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<XmlOpenElementRetirementFields>() }
}

/// 🧺️ Fields of the original XML cursor during bounded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct XmlCursorRetirementFields {
    text: String,
    start: usize,
    end: usize,
    pos: usize,
    trimmed: usize,
    last_work: usize,
    declaration_read: bool,
    comment: Option<BoundaryComment>,
    content_text: Option<ContentText>,
    epilog: XmlRetireVec<XmlNode>,
    phase: Phase,
    declaration: Option<XmlDeclaration>,
    doctype: Option<XmlDoctype>,
    prolog: XmlRetireVec<XmlNode>,
    open: XmlOpenElementVector,
    root: Option<XmlNode>,
}

impl semio_framework_value::retirement::RetireOwned for XmlDocumentCursor {
    type RetirementCursor = <XmlCursorRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        let Self { text, start, end, pos, trimmed, last_work, declaration_read, comment, content_text, epilog, phase, declaration, doctype, prolog, open, root } = self;
        semio_framework_value::retirement::RetireOwned::retirement_seed(XmlCursorRetirementFields { text, start, end, pos, trimmed, last_work, declaration_read, comment, content_text, epilog: XmlRetireVec(epilog), phase, declaration, doctype, prolog: XmlRetireVec(prolog), open: XmlOpenElementVector(open), root })
    }
    fn controlled_retirement_supported() -> bool { <XmlCursorRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<XmlCursorRetirementFields>() }
}
