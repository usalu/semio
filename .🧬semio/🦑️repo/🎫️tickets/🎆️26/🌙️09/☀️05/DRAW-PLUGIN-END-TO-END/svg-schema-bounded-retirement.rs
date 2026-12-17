/// 🪪️ Marks only SVG and XML owned elements whose retirement never waits on a loan.
#[doc(hidden)]
pub trait SvgReadyElement: semio_framework_value::retirement::RetireOwned + svg_retirement_sealed::Sealed {}

pub(crate) mod svg_retirement_sealed { pub trait Sealed {} }

/// 📦️ Retires an original SVG vector without scanning its elements.
#[doc(hidden)]
pub struct SvgRetireVec<T: SvgReadyElement>(pub Vec<T>);

impl<T: SvgReadyElement> semio_framework_value::retirement::RetireOwned for SvgRetireVec<T> {
    type RetirementCursor = <Vec<T> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::RetireOwned::retirement_seed(self.0) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { <Vec<T> as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<T>() }
}

/// 📦️ Retires an original SVG deque without scanning its elements.
#[doc(hidden)]
pub struct SvgRetireDeque<T: SvgReadyElement>(pub std::collections::VecDeque<T>);

impl<T: SvgReadyElement> semio_framework_value::retirement::RetireOwned for SvgRetireDeque<T> {
    type RetirementCursor = <std::collections::VecDeque<T> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::RetireOwned::retirement_seed(self.0) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { <std::collections::VecDeque<T> as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<T>() }
}

impl svg_retirement_sealed::Sealed for SvgAttr {}
impl svg_retirement_sealed::Sealed for SvgNode {}
impl svg_retirement_sealed::Sealed for TransformOp {}
impl svg_retirement_sealed::Sealed for SvgPoint {}
impl svg_retirement_sealed::Sealed for PathCommand {}
impl svg_retirement_sealed::Sealed for semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr {}
impl svg_retirement_sealed::Sealed for semio_s_artifact_stdio_xml::schema::snapshot::XmlNode {}
impl SvgReadyElement for SvgAttr {}
impl SvgReadyElement for SvgNode {}
impl SvgReadyElement for TransformOp {}
impl SvgReadyElement for SvgPoint {}
impl SvgReadyElement for PathCommand {}
impl SvgReadyElement for semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr {}
impl SvgReadyElement for semio_s_artifact_stdio_xml::schema::snapshot::XmlNode {}

/// 🧺️ Fields of one decoded attribute value during bounded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub enum SvgAttributeRetirementFields {
    Text(String), LocalReference(String), Number(f64), Length(SvgLength), ViewBox(ViewBox),
    Transform(SvgRetireVec<TransformOp>), Points(SvgRetireVec<SvgPoint>), PathData(SvgRetireVec<PathCommand>),
}
impl semio_framework_value::retirement::RetireOwned for SvgAttributeValue {
    type RetirementCursor = <SvgAttributeRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        let fields = match self {
            Self::Text(v) => SvgAttributeRetirementFields::Text(v),
            Self::LocalReference(v) => SvgAttributeRetirementFields::LocalReference(v),
            Self::Number(v) => SvgAttributeRetirementFields::Number(v),
            Self::Length(v) => SvgAttributeRetirementFields::Length(v),
            Self::ViewBox(v) => SvgAttributeRetirementFields::ViewBox(v),
            Self::Transform(v) => SvgAttributeRetirementFields::Transform(SvgRetireVec(v)),
            Self::Points(v) => SvgAttributeRetirementFields::Points(SvgRetireVec(v)),
            Self::PathData(v) => SvgAttributeRetirementFields::PathData(SvgRetireVec(v)),
        };
        semio_framework_value::retirement::RetireOwned::retirement_seed(fields)
    }
    fn controlled_retirement_supported() -> bool { <SvgAttributeRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<SvgAttributeRetirementFields>() }
}

/// 🧺️ Fields of one SVG attribute during bounded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct SvgAttrRetirementFields { name: String, value: SvgAttributeValue }
#[cfg(test)]
pub static SVG_ATTR_READY_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl semio_framework_value::retirement::RetireOwned for SvgAttr {
    type RetirementCursor = <SvgAttrRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool {
        #[cfg(test)] SVG_ATTR_READY_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        true
    }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::RetireOwned::retirement_seed(SvgAttrRetirementFields { name: self.name, value: self.value }) }
    fn controlled_retirement_supported() -> bool { <SvgAttrRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<SvgAttrRetirementFields>() }
}

/// 🧺️ Fields of one SVG node during bounded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[retire_owned(recursive)]
#[doc(hidden)]
pub enum SvgNodeRetirementFields {
    Element { name: String, attrs: SvgRetireVec<SvgAttr>, children: SvgRetireVec<SvgNode> },
    Text { text: String }, CData { text: String }, Comment { text: String }, ProcessingInstruction { target: String, data: String },
}
#[cfg(test)]
pub static SVG_NODE_READY_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl semio_framework_value::retirement::RetireOwned for SvgNode {
    type RetirementCursor = <SvgNodeRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool {
        #[cfg(test)] SVG_NODE_READY_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        true
    }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        let fields = match self {
            Self::Element { name, attrs, children } => SvgNodeRetirementFields::Element { name, attrs: SvgRetireVec(attrs), children: SvgRetireVec(children) },
            Self::Text { text } => SvgNodeRetirementFields::Text { text },
            Self::CData { text } => SvgNodeRetirementFields::CData { text },
            Self::Comment { text } => SvgNodeRetirementFields::Comment { text },
            Self::ProcessingInstruction { target, data } => SvgNodeRetirementFields::ProcessingInstruction { target, data },
        };
        semio_framework_value::retirement::RetireOwned::retirement_seed(fields)
    }
    fn controlled_retirement_supported() -> bool { <SvgNodeRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<SvgNodeRetirementFields>() }
}

/// 🧺️ Fields of one SVG document during bounded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct SvgDocumentRetirementFields { declaration: Option<XmlDeclaration>, doctype: Option<XmlDoctype>, prolog: SvgRetireVec<SvgNode>, root: Option<SvgNode>, epilog: SvgRetireVec<SvgNode> }
impl semio_framework_value::retirement::RetireOwned for SvgDocument {
    type RetirementCursor = <SvgDocumentRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        let Self { declaration, doctype, prolog, root, epilog } = self;
        semio_framework_value::retirement::RetireOwned::retirement_seed(SvgDocumentRetirementFields { declaration, doctype, prolog: SvgRetireVec(prolog), root, epilog: SvgRetireVec(epilog) })
    }
    fn controlled_retirement_supported() -> bool { <SvgDocumentRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<SvgDocumentRetirementFields>() }
}
