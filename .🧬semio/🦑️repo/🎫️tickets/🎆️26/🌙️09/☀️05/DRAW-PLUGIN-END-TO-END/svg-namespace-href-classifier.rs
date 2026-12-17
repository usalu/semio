//! 🔗️ Resolves href classification only from the actual completed namespace witness.
use semio_framework_value::{RetainedAllocationEffect,ValueError,ValueRefusalKind};
use super::namespace::{NamespaceLookup,NamespaceTarget};
use super::gate::ResolvedAttribute;
pub fn classify<const N:usize>(prefix:&str,local:&str,lookup:Option<&NamespaceLookup<'_,N>>,effect:&RetainedAllocationEffect<'_>)->Result<ResolvedAttribute,ValueError>{
 if effect.work_source_turn().is_none(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"href classification requires its original source"))}
 if local!="href"{return Ok(ResolvedAttribute::Other)}
 if prefix.is_empty(){return Ok(ResolvedAttribute::UnqualifiedHref)}
 let witness=lookup.ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"prefixed href requires its namespace witness"))?;
 if !witness.matches_source(effect){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"href namespace witness changed source"))}
 match witness.witness(){(found,NamespaceTarget::Xlink,Some(true))if found==prefix=>Ok(ResolvedAttribute::XlinkHref),(_,_,Some(false))=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"image href has a foreign namespace")),_=>Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"href namespace witness is incomplete or foreign"))}
}
