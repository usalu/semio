//! 🕳️ Native presence preserves a present JSON null separately from an absent field.

use super::GltfJson;
use semio_framework_value_native_owned::owned::{NativeMappedReceiver, NativeReceiveMap, tree::{NativeReceiveFactory, NativeValueSource}};

/// 🕳️ Receives present JSON directly into the real optional glTF field.
pub struct GltfJsonPresence;

impl NativeReceiveMap<GltfJson> for Option<GltfJson> {
    fn from_native(value: GltfJson) -> Self { Some(value) }
}

impl<I: NativeValueSource + ?Sized> NativeReceiveFactory<I, Option<GltfJson>> for GltfJsonPresence {
    type Receiver = NativeMappedReceiver<I, GltfJson, Option<GltfJson>>;
    fn receiver() -> Self::Receiver { NativeMappedReceiver::new() }
}

