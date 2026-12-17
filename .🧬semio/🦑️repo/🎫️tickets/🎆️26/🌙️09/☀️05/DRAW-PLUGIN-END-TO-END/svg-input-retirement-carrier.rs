/// 🧺️ Owns all remaining input, binder and unpublished output until funded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[retire_owned(always_ready, no_cold)]
pub struct SvgInputRetirement {
    cursor: XmlDocumentCursor,
    pending: Option<XmlDocument>,
    binding: Option<SvgBindingRetirement>,
    output: Option<SvgDocument>,
    failure: Option<String>,
}
