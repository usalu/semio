use crate::schema::snapshot::{SvgRetireDeque, SvgRetireVec};

struct SvgBindingElementVector(Vec<Element>);
impl semio_framework_value::retirement::RetireOwned for SvgBindingElementVector {
    type RetirementCursor = <Vec<Element> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::RetireOwned::retirement_seed(self.0) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { <Vec<Element> as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<Element>() }
}

/// 🧺️ Fields of a pending path during bounded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct SvgPendingPathRetirementFields {
    name: String,
    text: String,
    cursor: PathDataCursor,
    commands: SvgRetireVec<PathCommand>,
}
impl semio_framework_value::retirement::RetireOwned for PendingPath {
    type RetirementCursor = <SvgPendingPathRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        let Self { name, text, cursor, commands } = self;
        semio_framework_value::retirement::RetireOwned::retirement_seed(SvgPendingPathRetirementFields { name, text, cursor, commands: SvgRetireVec(commands) })
    }
    fn controlled_retirement_supported() -> bool { <SvgPendingPathRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<SvgPendingPathRetirementFields>() }
}

/// 🧺️ Fields of one binder frame during bounded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct SvgBindingElementRetirementFields {
    name: String,
    attrs: SvgRetireDeque<XmlAttr>,
    bound_attrs: SvgRetireVec<SvgAttr>,
    children: SvgRetireDeque<XmlNode>,
    bound_children: SvgRetireVec<SvgNode>,
}
impl semio_framework_value::retirement::RetireOwned for Element {
    type RetirementCursor = <SvgBindingElementRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        let Self { name, attrs, bound_attrs, children, bound_children } = self;
        semio_framework_value::retirement::RetireOwned::retirement_seed(SvgBindingElementRetirementFields { name, attrs: SvgRetireDeque(attrs), bound_attrs: SvgRetireVec(bound_attrs), children: SvgRetireDeque(children), bound_children: SvgRetireVec(bound_children) })
    }
    fn controlled_retirement_supported() -> bool { <SvgBindingElementRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<SvgBindingElementRetirementFields>() }
}

/// 🧺️ Fields of the binder carrier during bounded retirement.
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct SvgBinderRetirementFields {
    native: XmlDocument,
    output: SvgDocument,
    stack: SvgBindingElementVector,
    current: Option<XmlNode>,
    path: Option<PendingPath>,
}
impl semio_framework_value::retirement::RetireOwned for SvgBindingRetirement {
    type RetirementCursor = <SvgBinderRetirementFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { true }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn retirement_seed(self) -> Self::RetirementCursor {
        let Self { native, output, stack, current, path } = self;
        semio_framework_value::retirement::RetireOwned::retirement_seed(SvgBinderRetirementFields { native, output, stack: SvgBindingElementVector(stack), current, path })
    }
    fn controlled_retirement_supported() -> bool { <SvgBinderRetirementFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<SvgBinderRetirementFields>() }
}
