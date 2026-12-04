# Worksheet transfer reply inference

R9 failed at `capture-metadata.rs` because `NativeReceivingEffect::transfer_into<'reply, F: From<ValueError>>` could not infer its reply error `F`; the outcome destination's error type is a separate generic. The shared live file has since changed the call to `transfer_into::<ValueError>`. The enclosing advance returns `ValueError`, so that explicit choice satisfies the bound and unambiguously types the borrowed reply and its nested result. The other local call passes an already typed reply.

No production edit or Cargo run was made here. This is a structural check of the reported E0283; a fresh actual compiler run is required to validate the crate and subsequent code.
