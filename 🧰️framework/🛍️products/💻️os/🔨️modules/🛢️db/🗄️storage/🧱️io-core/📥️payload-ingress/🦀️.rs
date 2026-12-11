//! 📥️ Typed, bounded commands and receipts for a staged canonical payload.
use super::ContentHash;

/// 📨️ One ordered page, a commit turn, or cancellation of the owned stage.
pub enum DbIoPayloadIngressCommand<'a>{Append{offset:u64,bytes:&'a [u8]},Commit,Cancel}

/// 🧾️ A stage reports an address only after durable canonical publication.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DbIoPayloadIngressReceipt{Accepted{next_offset:u64},Pending,Committed{length:u64,hash:ContentHash},Cancelled}
