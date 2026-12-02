use std::mem::size_of;
use semio_os_spr::history::{RetainedHistorySourceDecode,RetainedHistorySourcePartial};
use semio_os_store_member_open::receiving::MemberHistoryReceiving;
use semio_os_store_text_io::OriginalSnapshotPackExport;
type OriginalRetirementFailure = semio_framework_value_retirement_contract::OriginalRetirementFailure;
macro_rules! layout { ($name:ident,$ty:ty) => { #[unsafe(no_mangle)] pub static $name:usize=size_of::<$ty>(); }; }
layout!(FAILURE,OriginalRetirementFailure);
layout!(HISTORY_SOURCE,RetainedHistorySourceDecode);
layout!(HISTORY_PARTIAL,RetainedHistorySourcePartial);
layout!(MEMBER_HISTORY,MemberHistoryReceiving);
layout!(PACK_EXPORT,OriginalSnapshotPackExport);
