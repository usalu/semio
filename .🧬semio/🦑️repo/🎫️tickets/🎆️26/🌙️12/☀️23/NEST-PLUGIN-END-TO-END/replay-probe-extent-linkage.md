# Replay probe operation extent linkage

Both replay probe sites referenced the absent `semio_os_spr::ids::EDIT_MAXIMUM_BYTES`. They now use the public `semio_os_spr::DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES`, which is defined as the same replication-ids edit bound used by canonical edit validation. The first rejects oversized incoming diff payloads; the second supplies the same maximum to the retained operation comparator and retains its existing capacity calculation. No limit or acceptance rule changed.

A focused extracted-bound Rust test and SQLite oracle passed for zero bytes, the inclusive maximum, one byte over, and the existing comparison capacity. The scoped WASI source-closure preflight read the derived-replay crate with zero refusals. These checks do not typecheck the entire native crate; the separately owned transition-candidate linkage remains outside this change.
