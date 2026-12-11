//! 📥️ Drives staged payload ingress through the admitted DbIo scheduler.
use super::{submit_db_io_task_admitted,DbError,DbIoBackendControl,DbIoResult,DbIoTask};
use db_io_core::{DbIoPages,DbIoPayloadIngress,DbIoPayloadIngressReceipt,DB_IO_PAGE_BYTES};
use semio_os_kernel::ContentHash;

/// 🌱️ Admits one backend-owned fixed-length stage.
pub async fn open_db_io_payload_ingress(backend:DbIoBackendControl,length:u64,expected:Option<ContentHash>)->Result<DbIoPayloadIngress,DbError>{
 let task=DbIoTask::PayloadIngressOpen{backend,length,expected};
 match submit_db_io_task_admitted(task).await?.finish().await?{DbIoResult::PayloadIngress(owner) if owner.key().backend==backend&&owner.length()==length=>Ok(owner),_=>Err(DbError::Internal("invalid payload ingress owner".to_string()))}
}
/// 📄️ Appends exactly one bounded page under the same affine authority.
pub async fn append_db_io_payload_ingress(owner:&mut DbIoPayloadIngress,offset:u64,input:DbIoPages)->Result<u64,DbError>{
 let length=input.len();if length==0||length>DB_IO_PAGE_BYTES||offset.checked_add(length as u64).is_none_or(|end|end>owner.length()){return Err(DbError::InvalidArgument("invalid payload ingress page".to_string()))}
 let end=offset+length as u64;let key=owner.key();
 let task=DbIoTask::PayloadIngressAppend{backend:key.backend,ingress:key,offset,input};
 match submit_db_io_task_admitted(task).await?.finish().await?{DbIoResult::PayloadIngressReceipt(DbIoPayloadIngressReceipt::Accepted{next_offset}) if next_offset==end=>Ok(next_offset),_=>Err(DbError::Internal("invalid payload ingress append receipt".to_string()))}
}
/// 🔐️ Returns the canonical address only after all declared bytes are committed.
pub async fn commit_db_io_payload_ingress(owner:&mut DbIoPayloadIngress)->Result<ContentHash,DbError>{
 let key=owner.key();let task=DbIoTask::PayloadIngressCommit{backend:key.backend,ingress:key};
 match submit_db_io_task_admitted(task).await?.finish().await?{DbIoResult::PayloadIngressReceipt(DbIoPayloadIngressReceipt::Committed{length,hash}) if length==owner.length()=>Ok(hash),_=>Err(DbError::Internal("invalid payload ingress commit receipt".to_string()))}
}
/// 🗑️ Cancels and retires the exact stage; dropping the owner also requests cleanup.
pub async fn cancel_db_io_payload_ingress(owner:DbIoPayloadIngress)->Result<(),DbError>{
 let key=owner.key();let task=DbIoTask::PayloadIngressCancel{backend:key.backend,ingress:key};
 match submit_db_io_task_admitted(task).await?.finish().await?{DbIoResult::PayloadIngressReceipt(DbIoPayloadIngressReceipt::Cancelled)=>Ok(()),_=>Err(DbError::Internal("invalid payload ingress cancellation receipt".to_string()))}
}
