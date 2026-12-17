/// 🪪️ Marks only owned XML elements whose readiness never depends on a loan.
#[doc(hidden)]
pub trait XmlReadyElement: semio_framework_value::retirement::RetireOwned + xml_retirement_sealed::Sealed {}

mod xml_retirement_sealed { pub trait Sealed {} }

/// 📦️ Retires an XML vector without first scanning its elements.
#[doc(hidden)]
pub struct XmlRetireVec<T: XmlReadyElement>(pub Vec<T>);

impl<T: XmlReadyElement> semio_framework_value::retirement::RetireOwned for XmlRetireVec<T> {
    type RetirementCursor = <Vec<T> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::RetireOwned::retirement_seed(self.0) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { <Vec<T> as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<T>() }
}

impl xml_retirement_sealed::Sealed for XmlAttr {}
impl xml_retirement_sealed::Sealed for XmlNode {}
impl xml_retirement_sealed::Sealed for XmlDtdDeclaration {}
impl XmlReadyElement for XmlAttr {}
impl XmlReadyElement for XmlNode {}
impl XmlReadyElement for XmlDtdDeclaration {}

/// 🧺️ Fields of one original XML node during bounded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[retire_owned(recursive)]
#[doc(hidden)]
pub enum XmlNodeRetirementFields {
    Element { name: String, attrs: XmlRetireVec<XmlAttr>, children: XmlRetireVec<XmlNode> },
    Text { text: String },
    CData { text: String },
    Comment { text: String },
    ProcessingInstruction { target: String, data: String },
}

#[cfg(test)]
pub static XML_NODE_READY_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl semio_framework_value::retirement::RetireOwned for XmlNode {
    type RetirementCursor = <XmlNodeRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool {
        #[cfg(test)] XML_NODE_READY_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        true
    }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        let fields = match self {
            Self::Element { name, attrs, children } => XmlNodeRetirementFields::Element { name, attrs: XmlRetireVec(attrs), children: XmlRetireVec(children) },
            Self::Text { text } => XmlNodeRetirementFields::Text { text },
            Self::CData { text } => XmlNodeRetirementFields::CData { text },
            Self::Comment { text } => XmlNodeRetirementFields::Comment { text },
            Self::ProcessingInstruction { target, data } => XmlNodeRetirementFields::ProcessingInstruction { target, data },
        };
        semio_framework_value::retirement::RetireOwned::retirement_seed(fields)
    }
    fn controlled_retirement_supported() -> bool { <XmlNodeRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<XmlNodeRetirementFields>() }
}

/// 🧺️ Fields of one original document during bounded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct XmlDocumentRetirementFields {
    root: Option<XmlNode>,
    doctype: Option<XmlDoctype>,
    declaration: Option<XmlDeclaration>,
    prolog: XmlRetireVec<XmlNode>,
    epilog: XmlRetireVec<XmlNode>,
}

impl semio_framework_value::retirement::RetireOwned for XmlDocument {
    type RetirementCursor = <XmlDocumentRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        let Self { root, doctype, declaration, prolog, epilog } = self;
        semio_framework_value::retirement::RetireOwned::retirement_seed(XmlDocumentRetirementFields { root, doctype, declaration, prolog: XmlRetireVec(prolog), epilog: XmlRetireVec(epilog) })
    }
    fn controlled_retirement_supported() -> bool { <XmlDocumentRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<XmlDocumentRetirementFields>() }
}

/// 🧺️ Fields of one original document type declaration during bounded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct XmlDoctypeRetirementFields {
    prolog_position: u64,
    name: String,
    external_id: Option<XmlExternalId>,
    declarations: XmlRetireVec<XmlDtdDeclaration>,
}

impl semio_framework_value::retirement::RetireOwned for XmlDoctype {
    type RetirementCursor = <XmlDoctypeRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        let Self { prolog_position, name, external_id, declarations } = self;
        semio_framework_value::retirement::RetireOwned::retirement_seed(XmlDoctypeRetirementFields { prolog_position, name, external_id, declarations: XmlRetireVec(declarations) })
    }
    fn controlled_retirement_supported() -> bool { <XmlDoctypeRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<XmlDoctypeRetirementFields>() }
}
