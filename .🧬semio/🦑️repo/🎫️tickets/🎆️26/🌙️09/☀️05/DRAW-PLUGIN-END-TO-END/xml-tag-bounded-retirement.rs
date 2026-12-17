/// 🧺️ A vector whose XML attributes own only strings and therefore are always retirement-ready.
struct XmlTagAttributes(Vec<XmlAttr>);

impl semio_framework_value::retirement::RetireOwned for XmlTagAttributes {
    type RetirementCursor = <Vec<XmlAttr> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::RetireOwned::retirement_seed(self.0) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { <Vec<XmlAttr> as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<XmlAttr>() }
}

/// 🧳️ Retains the exact tag fields while each bounded child is retired.
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct XmlTagRetirementFields {
    name: String,
    attrs: XmlTagAttributes,
    attr_name: String,
    attr_value: String,
    pending: Option<XmlTagItem>,
    pos: usize,
    entity: Option<usize>,
    entity_number: Option<(u32, u32, bool)>,
    end: Option<(usize, bool)>,
    source_identity: Option<(usize, usize, usize)>,
    name_done: bool,
    last: Option<XmlTagItem>,
}

impl semio_framework_value::retirement::RetireOwned for XmlTagAccumulator {
    type RetirementCursor = <XmlTagRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        let Self { name, attrs, attr_name, attr_value, pending, pos, entity, entity_number, end, source_identity, name_done, last } = self;
        semio_framework_value::retirement::RetireOwned::retirement_seed(XmlTagRetirementFields { name, attrs: XmlTagAttributes(attrs), attr_name, attr_value, pending, pos, entity, entity_number, end, source_identity, name_done, last })
    }
    fn controlled_retirement_supported() -> bool { <XmlTagRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<XmlTagRetirementFields>() }
}
