//! 🪟️ Caller-owned source-view slot for a separately admitted projection action.
use super::*;

/// 🧵️ Retains a borrowed text view from the same original source until paid release.
pub struct BorrowedTextSourceSlot<'a>{identity:usize,value:Option<&'a str>}
impl<'a> BorrowedTextSourceSlot<'a>{
    /// 🌱️ Binds the original immutable source identity without copying its content.
    pub fn new(source:&'a dyn FieldProjectionSource)->Self{Self{identity:source.projection_identity(),value:None}}
    /// 👁️ Lends the parked view without transferring custody from the slot.
    pub fn view(&self)->Option<&str>{self.value}
    /// 📍️ Reports whether no source view is retained.
    pub fn is_empty(&self)->bool{self.value.is_none()}
    /// 🎟️ Performs one externally admitted original-source projection and marks the attempted work.
    pub fn borrow_effect(&mut self,source:&'a dyn FieldProjectionSource,path:&[usize],intrinsic:bool,performed:&mut bool)->Result<(),ValueError>{
        if self.value.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed text source slot is occupied"))}
        if source.projection_identity()!=self.identity{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed text source identity changed"))}
        *performed=true;
        let view=source.projection_view(path)?;
        self.value=Some(match(view,intrinsic){(V::Text(text),false)|(V::IntrinsicText(text),true)=>text,_=>return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"borrowed text projection changed"))});
        Ok(())
    }
    /// 🍂️ Releases one parked source view through a caller-owned work marker.
    pub fn release_effect(&mut self,performed:&mut bool)->bool{
        if self.value.is_none(){return true}
        self.value=None;*performed=true;true
    }
}

#[cfg(test)]
#[path="🧪️tests/text-source.rs"]
mod tests;
