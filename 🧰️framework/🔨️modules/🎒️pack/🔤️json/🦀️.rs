//! 🧾️ `pack_json` — an owned, spec-correct streaming JSON reader and writer: the replacement for `serde_json`; the syntax core lives in `semio-framework-pack-json-core`.

pub use semio_framework_pack_json_core::*;

#[path = "📥️decode/🫳️borrowed/🎟️paid-window/🧭️token/🦀️.rs"]
mod paid_token;
pub use paid_token::{paid_json_token_demand, paid_token_lookahead, step_paid_json_token, JsonPaidTokenTurn};

#[path = "📥️decode/🫳️borrowed/🎟️paid-window/🔢️number/🦀️.rs"]
mod paid_number;
pub use paid_number::{paid_number_history_lookahead, paid_number_lookahead, step_paid_json_number, JsonPaidNumberTurn, JSON_PAID_MAX_NUMERIC_WORK};

#[path = "📥️decode/🫳️borrowed/🎟️paid-window/🧳️receiver/🦀️.rs"]
mod paid_receiver;
pub use paid_receiver::{JsonPaidGrammarReceiver, JsonPaidReceiveStep};

#[path = "📥️decode/🫳️borrowed/🎟️paid-window/🧳️session/🦀️.rs"]
mod paid_session;
pub use paid_session::{JsonPaidGrammarSession, JsonPaidSessionDemand, JsonPaidSessionStep, JSON_PAID_MAX_SESSION_NUMBER_WORK};

#[path = "🎛️controlled-and-borrowed-bridge/🫗️sink/📦paged/🦀️.rs"]
mod borrowed_paged_output;
pub use borrowed_paged_output::JsonBorrowedPagedOutput;

#[path="📥️decode/🧳️receiving/🦀️.rs"]
pub mod original_receiving;
pub use original_receiving::{OriginalJsonReceiving,JsonInputPolicy,close_native_receiver};

#[macro_export]
macro_rules! json {
    (null) => { $crate::Value::Null };
    (true) => { $crate::Value::Bool(true) };
    (false) => { $crate::Value::Bool(false) };
    ([]) => { $crate::Value::Array(::std::vec::Vec::new()) };
    ([ $($tt:tt)+ ]) => {
        $crate::Value::Array($crate::json_array_internal!(@collect [] $($tt)+))
    };
    ({}) => { $crate::Value::Object($crate::Object::new()) };
    ({ $($tt:tt)+ }) => {
        $crate::Value::Object({
            let mut __object = $crate::Object::new();
            $crate::json_object_internal!(__object $($tt)+);
            __object
        })
    };
    ($other:expr) => {{
        use $crate::ToValue as _;
        $crate::from_dsl_value(&(&$other).to_value())
    }};
}

#[macro_export]
#[doc(hidden)]
macro_rules! json_array_internal {
    (@collect [$($elems:expr,)*]) => {
        ::std::vec![$($elems),*]
    };
    (@collect [$($elems:expr,)*] null $(, $($rest:tt)*)?) => {
        $crate::json_array_internal!(@collect [$($elems,)* $crate::json!(null),] $($($rest)*)?)
    };
    (@collect [$($elems:expr,)*] [$($array:tt)*] $(, $($rest:tt)*)?) => {
        $crate::json_array_internal!(@collect [$($elems,)* $crate::json!([$($array)*]),] $($($rest)*)?)
    };
    (@collect [$($elems:expr,)*] {$($object:tt)*} $(, $($rest:tt)*)?) => {
        $crate::json_array_internal!(@collect [$($elems,)* $crate::json!({$($object)*}),] $($($rest)*)?)
    };
    (@collect [$($elems:expr,)*] $next:expr $(, $($rest:tt)*)?) => {
        $crate::json_array_internal!(@collect [$($elems,)* $crate::json!($next),] $($($rest)*)?)
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! json_object_internal {
    ($object:ident) => {};
    ($object:ident $key:literal : null $(, $($rest:tt)*)?) => {
        $object.insert($key, $crate::json!(null));
        $crate::json_object_internal!($object $($($rest)*)?);
    };
    ($object:ident $key:literal : [$($array:tt)*] $(, $($rest:tt)*)?) => {
        $object.insert($key, $crate::json!([$($array)*]));
        $crate::json_object_internal!($object $($($rest)*)?);
    };
    ($object:ident $key:literal : {$($inner:tt)*} $(, $($rest:tt)*)?) => {
        $object.insert($key, $crate::json!({$($inner)*}));
        $crate::json_object_internal!($object $($($rest)*)?);
    };
    ($object:ident $key:literal : $value:expr $(, $($rest:tt)*)?) => {
        $object.insert($key, $crate::json!($value));
        $crate::json_object_internal!($object $($($rest)*)?);
    };
}

#[cfg(feature = "testkit")]
#[doc(hidden)]
pub mod testkit {
    pub use semio_framework_pack_json_canonical::testkit::tree;
    pub type JsonLexeme = super::JsonLexeme;
}

/// 🛬️ Native JSON schema recipients use the actual first-party decoding owner.
pub use semio_framework_value_native_owned::native_decoding;
pub use semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary;

#[path="👁️borrow/🦀️.rs"]
mod native_borrow;
pub use native_borrow::{JsonBorrowProjection,JsonBorrowKey,JsonBorrowContext,JsonBorrowNode,JsonNativeBorrow,JsonBorrowNoContext,JsonNativeSource,json_borrow_absent,json_borrow_native};

pub use semio_framework_value::ValueError as JsonBorrowError;
