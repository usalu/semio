/// 🧺️ Owns all remaining input, binder and unpublished output until funded retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct SvgInputRetirement {
    cursor: XmlDocumentCursor,
    tag_capture: Option<XmlTagCapture>,
    tag_accumulator: Option<XmlTagAccumulator>,
    pending: Option<XmlDocument>,
    binding: Option<SvgBindingRetirement>,
    output: Option<SvgDocument>,
    failure: Option<String>,
}
