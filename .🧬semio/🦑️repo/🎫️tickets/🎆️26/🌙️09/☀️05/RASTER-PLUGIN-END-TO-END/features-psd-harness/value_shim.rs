use std::borrow::Cow;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueRefusalKind { InvalidValue, Canceled, OwnershipLimit, AllocationFailed, WorkLimit, DepthLimit, UnsupportedOwner, InvariantViolated }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueError { pub kind: ValueRefusalKind, pub message: Cow<'static, str> }
impl ValueError {
    pub fn new(kind: ValueRefusalKind, message: impl Into<String>) -> Self { Self { kind, message: Cow::Owned(message.into()) } }
    pub const fn literal(kind: ValueRefusalKind, message: &'static str) -> Self { Self { kind, message: Cow::Borrowed(message) } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RetirementDemand { pub copy_bytes: usize, pub capacity_bytes: usize, pub release_bytes: usize, pub depth: usize }
