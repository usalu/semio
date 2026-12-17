/// 🛡️ Admits the exact Draw Pack envelope and borrows the unchanged body.
pub fn borrow_pack_body<'a>(bytes:&'a [u8],control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<&'a [u8],semio_framework_value::ValueError>{
    store::semio_format::unwrap_binary_controlled(bytes,<DrawingSnapshot as pack::snapshot::ArtifactDsl>::envelope_id(),store::semio_format::Component::Pack,1,control)
}
