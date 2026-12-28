//! 🔢️ Attribute map and defaults of the glTF snapshot: the ordered accessor name codec and the spec-mandated scalar defaults with their omission predicates. See [`super`].

//#region 🔖️OrderedAttrMap
/// 🔢️ Retains ordered accessor names under cumulative ownership and cancellation.
pub(super) fn ordered_attr_map_to_value_controlled(attrs: &[(String, usize)], control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_value::DslValue, semio_framework_value::ValueError> {
    control.scoped_stage(|control| {
        control.begin_stage(attrs.len())?;
        let mut output = control.allocate_vec(attrs.len())?;
        for (key, value) in attrs { output.push((control.copy_text(key)?, semio_framework_value::ToValue::to_value_controlled(value, control)?)); control.step()?; }
        Ok(semio_framework_value::DslValue::Object(output))
    })
}

pub(super) fn ordered_attr_map_to_value(attrs: &[(String, usize)]) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::object(attrs.iter().map(|(k, v)| (k.clone(), semio_framework_value::ToValue::to_value(v))))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn ordered_attr_map_from_value(value: semio_framework_value::DslValue) -> Result<Vec<(String, usize)>, semio_framework_value::ValueError> {
    let entries = semio_framework_value::DslValue::into_object(value)?;
    entries.into_iter().map(|(k, v)| Ok((k, semio_framework_value::FromValue::from_value(v)?))).collect()
}
//#endregion 🔖️OrderedAttrMap

/// 🗂️ The incremental original attribute object and its pending scalar members.
#[derive(semio_framework_value::RetireOwned)]
#[retire_owned(recursive)]
pub enum GltfAttributeTree {
    Invalid,
    Index(usize),
    Text(String),
    Array(Vec<GltfAttributeTree>),
    Object(Vec<(String, usize)>),
}

#[cfg(test)]
#[path = "🧪️tests/recursive-retirement.rs"]
mod recursive_retirement_tests;

impl semio_framework_value_native_owned::owned::tree::bulk::NativeTreeValue for GltfAttributeTree {
    type ObjectMember = usize;
    fn is_object_member(value: &Self) -> bool { matches!(value, Self::Index(_)) }
    fn into_object_member(value: Self) -> usize { match value { Self::Index(index) => index, _ => unreachable!("validated attribute member") } }
    fn object_member_message() -> &'static str { "glTF attribute indices must be exact unsigned integers" }
    fn null() -> Self { Self::Invalid }
    fn boolean(_: bool) -> Self { Self::Invalid }
    fn number(value: semio_framework_value::Number) -> Result<Self, semio_framework_value::ValueError> {
        value.as_u64().and_then(|value| usize::try_from(value).ok()).map(Self::Index).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "glTF attribute index must be an exact unsigned integer"))
    }
    fn text(value: String) -> Self { Self::Text(value) }
    fn array(value: Vec<Self>) -> Self { Self::Array(value) }
    fn object(value: Vec<(String, usize)>) -> Self { Self::Object(value) }
    fn sorted_unique_objects() -> bool { false }
    fn scalar_copy_bytes(kind: semio_framework_value_native_owned::owned::tree::NativeTreeKind) -> usize {
        match kind { semio_framework_value_native_owned::owned::tree::NativeTreeKind::Bool => std::mem::size_of::<bool>(), semio_framework_value_native_owned::owned::tree::NativeTreeKind::Number => std::mem::size_of::<semio_framework_value::Number>(), _ => 0 }
    }
    fn depth_message() -> &'static str { "glTF attribute value exceeds native receiving depth" }
    fn duplicate_message() -> &'static str { "glTF attributes repeat a member" }
}

impl<I: semio_framework_value_native_owned::owned::tree::NativeValueSource + ?Sized> semio_framework_value::NativeReceive<I> for GltfAttributeTree {
    type Receiver = semio_framework_value_native_owned::owned::tree::bulk::NativeTreeReceiver<I, Self>;
    fn receiver() -> Self::Receiver { Self::Receiver::new() }
}

pub(super) fn validate_attribute_tree(value: &GltfAttributeTree) -> Result<(), semio_framework_value::ValueError> {
    if matches!(value, GltfAttributeTree::Object(_)) { Ok(()) } else { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "glTF attributes must be an object")) }
}

pub(super) fn take_attribute_tree(value: GltfAttributeTree) -> Vec<(String, usize)> {
    match value { GltfAttributeTree::Object(entries) => entries, _ => unreachable!("validated attribute object") }
}

impl semio_framework_value_native_owned::owned::NativeReceiveTryMap<GltfAttributeTree> for Vec<(String, usize)> {
    fn validate_native(value: &GltfAttributeTree) -> Result<(), semio_framework_value::ValueError> { validate_attribute_tree(value) }
    fn from_valid_native(value: GltfAttributeTree) -> Self { take_attribute_tree(value) }
}

/// 🗂️ Selects the original ordered attribute object receiver for a vector field.
pub struct GltfAttributeMap;
impl<I: semio_framework_value_native_owned::owned::tree::NativeValueSource + ?Sized> semio_framework_value_native_owned::owned::tree::NativeReceiveFactory<I, Vec<(String, usize)>> for GltfAttributeMap {
    type Receiver = semio_framework_value_native_owned::owned::NativeTryMappedReceiver<I, GltfAttributeTree, Vec<(String, usize)>>;
    fn receiver() -> Self::Receiver { Self::Receiver::new() }
}

//#region 🔖️SpecDefaults
/// 📐️ glTF 2.0 spec-mandated scalar defaults, applied on read when the JSON key is absent and
/// omitted on write when the in-memory value still equals the default -- a documented (and, for
/// this fixture set, byte-exact) normal form: a field is either genuinely absent or explicitly
/// non-default in every real document this codec has seen.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) const fn default_one_f64() -> f64 {
    1.0
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn is_one_f64(v: &f64) -> bool {
    *v == 1.0
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) const fn default_zero_u64() -> u64 {
    0
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn is_zero_u64(v: &u64) -> bool {
    *v == 0
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) const fn default_zero_usize() -> usize {
    0
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn is_zero_usize(v: &usize) -> bool {
    *v == 0
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) const fn default_wrap() -> u64 {
    10497
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn is_default_wrap(v: &u64) -> bool {
    *v == 10497
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) const fn default_alpha_cutoff() -> f64 {
    0.5
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn is_default_alpha_cutoff(v: &f64) -> bool {
    *v == 0.5
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) const fn default_vec3_zero() -> [f64; 3] {
    [0.0, 0.0, 0.0]
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn is_vec3_zero(v: &[f64; 3]) -> bool {
    *v == [0.0, 0.0, 0.0]
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) const fn default_vec4_one() -> [f64; 4] {
    [1.0, 1.0, 1.0, 1.0]
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn is_vec4_one(v: &[f64; 4]) -> bool {
    *v == [1.0, 1.0, 1.0, 1.0]
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn is_false(v: &bool) -> bool {
    !*v
}
//#endregion 🔖️SpecDefaults
