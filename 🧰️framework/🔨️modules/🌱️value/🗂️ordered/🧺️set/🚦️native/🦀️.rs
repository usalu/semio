//! 🧺️ Controlled factories over the actual retained membership owner.
use super::*;
use crate::ordered::SharedOwner;
use crate::{NativeDecodeControl,NativeEncodeControl,ValueRefusalKind};
use semio_framework_value_native_ordered_engine::{Entry,Node};
type Result<T>=std::result::Result<T,ValueError>;
/// 🛫️ Copies actual ordered membership directly into an admitted intrinsic array.
pub(super) fn encode(value:&OrderedSet,control:&mut NativeEncodeControl<'_>)->Result<DslValue>{control.scoped_depth(64,|control|control.scoped_stage(|control|{control.begin_stage(value.len())?;let mut output=Vec::<DslValue>::guard_decoded(control.allocate_vec(value.len())?);for key in value{output.get_mut().push(DslValue::String(control.copy_text(key)?));control.step()?;}Ok(DslValue::Array(output.take()))}))}
/// 🛬️ Admits each member before it joins the guarded set; a refusal retires the partial set.
pub(super) fn decode(value:&DslValue,control:&mut NativeDecodeControl<'_>)->Result<OrderedSet>{control.scoped_depth(64,|control|control.scoped_stage(|control|{
    control.checkpoint()?;
    let DslValue::Array(items)=value else{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"expected an array for OrderedSet"))};
    control.begin_stage(items.len())?;
    let row=SharedOwner::<Entry<()>>::allocation_bytes()+SharedOwner::<Node<()>>::allocation_bytes()+SharedOwner::<String>::allocation_bytes()+SharedOwner::<()>::allocation_bytes();
    let mut set=OrderedSet::new().guard_decoded();
    for item in items{
        let key=String::from_value_controlled(item,control)?;
        control.charge(row)?;
        set.get_mut().insert(key);
        control.step()?;
    }
    Ok(set.take())
}))}
