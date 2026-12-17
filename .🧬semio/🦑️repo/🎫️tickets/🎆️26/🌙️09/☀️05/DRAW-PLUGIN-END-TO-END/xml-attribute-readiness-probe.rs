pub static ATTRIBUTE_READY_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub struct XmlAttr { pub name: String, pub value: String }

#[derive(semio_framework_value::RetireOwned)]
pub struct XmlAttributeProbeFields { name: String, value: String }

impl semio_framework_value::retirement::RetireOwned for XmlAttr {
    type RetirementCursor = <XmlAttributeProbeFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool {
        ATTRIBUTE_READY_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        true
    }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        semio_framework_value::retirement::RetireOwned::retirement_seed(XmlAttributeProbeFields { name: self.name, value: self.value })
    }
    fn controlled_retirement_supported() -> bool { <XmlAttributeProbeFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<XmlAttributeProbeFields>() }
}
