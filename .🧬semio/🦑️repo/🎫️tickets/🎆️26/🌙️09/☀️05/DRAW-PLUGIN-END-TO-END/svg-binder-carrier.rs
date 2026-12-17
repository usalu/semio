/// 🧺️ Owns all binder allocations until their funded retirement completes.
#[derive(semio_framework_value::RetireOwned)]
#[retire_owned(always_ready, no_cold)]
pub struct SvgBindingRetirement {
    native: XmlDocument,
    output: SvgDocument,
    stack: Vec<Element>,
    current: Option<XmlNode>,
    path: Option<PendingPath>,
}
