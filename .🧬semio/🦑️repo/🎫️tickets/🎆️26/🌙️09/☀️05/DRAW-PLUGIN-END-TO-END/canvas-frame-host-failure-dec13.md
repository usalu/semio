# Guarded mounted producer failure sink

The private stage `wgpu-canvas-frame-host-failure-dec13.zip`, SHA-256 `64be991f1ca04446d33272990eeacaeb84bc77a5fd5aefc9a062a8608f8bceb0`, is a child of `wgpu-mounted-canvas-private-painter-candidate-dec13.zip`, SHA-256 `faf63439c212c7946f84cbb44ecfe0c0f3c484fa8bab06eb3ab01216ede7957a`. The existing document frame cursor lends its owned failure slot to the actual scene host. The managed scene path now moves an error into that slot instead of discarding it. An occupied slot faults rather than being overwritten.

The caller sets `managed_enabled` to false: managed scene preparation remains pending until same-source decoder borrowing, disjoint frame/producer grants, receipt settlement, and interrupted-action recovery are composed. A missing producer and unmanaged slots retain the preexisting path. The current single error slot is suitable only while this gate is closed; nested loan and producer errors need separate slots before activation.

Run `20261213T073158615Z-54254-x0ims3` parsed both staged production modules and checked the gate's finite cases against SQLite 3.50.4. The separately linked original-job fixture tests owned failure retirement in `canvas-frame-producer-partition-dec13.md`. This stage has not been typechecked as a complete renderer or executed through a live scene host.

Run `20261213T073314283Z-55921-b7eock` additionally compiled the exact extracted host branch against small native test doubles. It verifies absent and unmanaged producers, disabled admission, retained producer error without early destruction, and rejection of an occupied sink without a second producer call. This is branch-level proof, not a complete renderer typecheck.
