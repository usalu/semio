//! 🪪️ Affine custody and bounded release signals for staged payload ingress.
use super::{db_io_backend_parts,DbError,DbIoBackendControl,DB_IO_BACKEND_CONTROLS};
use std::sync::{Mutex,atomic::{AtomicU32,Ordering}};

pub const DB_IO_PAYLOAD_INGRESSES:usize=32;

/// 🧷 Identifies a backend-issued ingress generation and slot.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct DbIoPayloadIngressKey{pub backend:DbIoBackendControl,pub slot:u16,pub generation:u64}

/// 🪪️ Holds the sole caller authority for a fixed declared payload extent.
pub struct DbIoPayloadIngress{key:DbIoPayloadIngressKey,length:u64}

/// 🛎️ Lets the backend detect cancellation or loss of the exact ingress owner.
pub struct DbIoPayloadIngressRelease(DbIoPayloadIngressKey);

struct Signal{key:Option<DbIoPayloadIngressKey>,requested:bool}
static SIGNALS:[[Mutex<Signal>;DB_IO_PAYLOAD_INGRESSES];DB_IO_BACKEND_CONTROLS]=[const{[const{Mutex::new(Signal{key:None,requested:false})};DB_IO_PAYLOAD_INGRESSES]};DB_IO_BACKEND_CONTROLS];
static PENDING:[AtomicU32;DB_IO_BACKEND_CONTROLS]=[const{AtomicU32::new(0)};DB_IO_BACKEND_CONTROLS];
pub const DB_IO_PAYLOAD_INGRESS_STATIC_BACKING_BYTES:u64=(std::mem::size_of_val(&SIGNALS)+std::mem::size_of_val(&PENDING)) as u64;

/// ⏰️ Reports whether a backend has a stage awaiting cancellation cleanup.
pub fn db_io_payload_ingress_release_pending(backend:DbIoBackendControl)->bool{
 let (index,_)=db_io_backend_parts(backend);PENDING.get(usize::from(index)).is_some_and(|pending|pending.load(Ordering::Acquire)!=0)
}
fn signal(key:DbIoPayloadIngressKey)->Option<std::sync::MutexGuard<'static,Signal>>{
 let (backend,_)=db_io_backend_parts(key.backend);Some(SIGNALS.get(usize::from(backend))?.get(usize::from(key.slot))?.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
}
fn pending(key:DbIoPayloadIngressKey)->Option<(&'static AtomicU32,u32)>{
 let (backend,_)=db_io_backend_parts(key.backend);Some((PENDING.get(usize::from(backend))?,1u32.checked_shl(u32::from(key.slot))?))
}
impl DbIoPayloadIngress{
 /// 🌱️ Admits an unused backend slot without replacing an earlier live generation.
 pub fn new(key:DbIoPayloadIngressKey,length:u64)->Result<(Self,DbIoPayloadIngressRelease),DbError>{
  if key.generation==0{return Err(DbError::InvalidArgument("invalid payload ingress generation".to_string()))}
  let (bits,bit)=pending(key).ok_or_else(||DbError::InvalidArgument("invalid payload ingress slot".to_string()))?;
  let mut cell=signal(key).ok_or_else(||DbError::InvalidArgument("invalid payload ingress backend".to_string()))?;
  if cell.key.is_some(){return Err(DbError::Conflict("payload ingress slot is occupied".to_string()))}
  bits.fetch_and(!bit,Ordering::Release);*cell=Signal{key:Some(key),requested:false};
  Ok((Self{key,length},DbIoPayloadIngressRelease(key)))
 }
 /// 🔑️ Returns the exact backend-issued generation.
 pub fn key(&self)->DbIoPayloadIngressKey{self.key}
 /// 📏️ Returns the fixed declared extent.
 pub fn length(&self)->u64{self.length}
}
impl Drop for DbIoPayloadIngress{
 fn drop(&mut self){
  let Some(mut cell)=signal(self.key)else{return};
  if cell.key!=Some(self.key)||cell.requested{return}
  cell.requested=true;if let Some((bits,bit))=pending(self.key){bits.fetch_or(bit,Ordering::Release);}
  drop(cell);super::request_controller(self.key.backend);
 }
}
impl DbIoPayloadIngressRelease{
 /// 🔎️ Observes a dropped owner or an invalidated backend slot.
 pub fn requested(&self)->bool{signal(self.0).is_none_or(|cell|cell.key!=Some(self.0)||cell.requested)}
}
impl Drop for DbIoPayloadIngressRelease{
 fn drop(&mut self){
  let Some(mut cell)=signal(self.0)else{return};
  if cell.key==Some(self.0){*cell=Signal{key:None,requested:false};if let Some((bits,bit))=pending(self.0){bits.fetch_and(!bit,Ordering::Release);}}
 }
}

#[cfg(test)]
#[path="🪪️owner-test.rs"]
mod tests;
