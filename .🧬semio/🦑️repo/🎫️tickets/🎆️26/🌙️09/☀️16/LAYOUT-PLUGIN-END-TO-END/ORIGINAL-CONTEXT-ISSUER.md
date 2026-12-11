# Retained Tool Original Host

Both mounted retained context birth sites, typed command dispatch and the action route, capture the same reactor actor's host_for_instance(meta.instance_id) before issuing the immutable owned context. They capture a RetainedOriginalHost weak actor scope rather than a strong registry owner. The context exposes original_host() as a borrowed handle and asserts its instance equals the captured app instance. No reactor-local registry relocation or new dependency cycle was needed.

The weak handle is moved into ContextOwnedFields during context retirement, where the normal controlled retirement derives and funds its release. The actor registry owns the epoch and revokes it on instance close. Host scope submission and retirement tests are owned by the registry change. Rust/native verification remains pending the shared host-capacity queue; neither the consumer nor a full guest/shell transfer is asserted complete here.

A focused Rust retirement law and neutral distinct-instance fixture were added; third-party Ajv independently validated the fixture. The Rust law and full build remain unexecuted.
