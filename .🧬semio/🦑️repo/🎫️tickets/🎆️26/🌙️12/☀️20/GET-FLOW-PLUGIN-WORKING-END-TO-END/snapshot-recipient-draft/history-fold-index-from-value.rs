impl<V:semio_framework_value::FromValue> semio_framework_value::FromValue for HistoryFoldIndex<String,V> {
    fn from_value(value:semio_framework_value::DslValue)->Result<Self,ValueError> {
        let mut index=Self::new();for(key,value)in value.into_object()? {if index.contains_key(&key){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"duplicate ordered key"));}index.insert(key,V::from_value(value)?);}Ok(index)
    }
    fn from_value_controlled(value:&semio_framework_value::DslValue,control:&mut semio_framework_value::NativeDecodeControl<'_>)->Result<Self,ValueError>{control.scoped_depth(64,|control|control.scoped_stage(|control|{
        let entries=value.object_controlled(control)?;control.begin_stage(entries.len())?;
        let mut index=<Self as semio_framework_value::FromValue>::guard_decoded(Self::new());
        for(key,value)in entries{
            control.charge(std::mem::size_of::<FoldIndexNode<String,V>>())?;
            let key=control.copy_text(key)?;
            let value=V::from_value_controlled(value,control)?;
            index.get_mut().insert(key,value);
            control.step()?;
        }
        Ok(index.take())
    }))}
    fn default_value_controlled(control:&mut semio_framework_value::NativeDecodeControl<'_>)->Result<Self,ValueError>{control.checkpoint()?;Ok(Self::new())}
    fn retire_decoded(self){for(_,value)in self{V::retire_decoded(value)}}
}
#[cfg(test)]
#[path="🧪️tests/🔁️decode/🦀️.rs"]
mod decode_tests;
