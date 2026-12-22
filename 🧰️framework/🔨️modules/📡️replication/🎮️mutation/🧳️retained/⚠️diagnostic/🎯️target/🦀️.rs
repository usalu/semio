//! 🎯️ Original diagnostic slots borrow their real source rather than owning projections.
use semio_framework_value::retained_clone::RetainedCloneRef;
use semio_framework_value_paged_text::paged_text::TextReadView;

/// 🏷️ One declared target or message detail keeps its original source authority.
#[derive(Clone,Copy)]
pub enum RetainedDiagnosticTarget<'a>{Original(RetainedCloneRef<'a,String>),Literal(&'static str),Unsigned(RetainedCloneRef<'a,u32>),Text(TextReadView<'a>),Number(f64)}
impl<'a> RetainedDiagnosticTarget<'a>{
 /// 🪪️ Distinguishes authorities that require different original binding rules.
 pub const fn kind(&self)->u8{match self{Self::Original(_)=>1,Self::Literal(_)=>2,Self::Unsigned(_)=>3,Self::Text(_)=>4,Self::Number(_)=>5}}
 /// 👁️ Lends text after the enclosing owner has checked the original slot binding.
 pub(crate) fn text(&self)->Option<TextReadView<'a>>{match *self{Self::Original(source)=>Some(TextReadView::from_str(source.get())),Self::Literal(source)=>Some(TextReadView::from_str(source)),Self::Text(source)=>Some(source),_=>None}}
}
