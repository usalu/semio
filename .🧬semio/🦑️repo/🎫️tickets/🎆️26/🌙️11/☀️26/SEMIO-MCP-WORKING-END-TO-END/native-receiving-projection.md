# Native Receiving Projection

The successor gateway compiler reported an absent `OriginalNativeReceivingOutcome::retained_output` in the typed failure projection. The receiving owner exposes the complete `call`: successful output is in `Ok`, while a failed native call can retain output in its `output` field. The projection now borrows either case directly, as the adjacent retirement projection already does, preserving all independent refusal fields without adding an API or dependency.

A focused static check failed on the missing direct borrow before the one-line fix and passed afterward. The existing language-neutral `🧵️job/⚠️failure/🧪️fixtures/🛬️native-source/🔣️.json` typed cases and `typed_native_frame_projection_borrows_the_original_output` Rust test cover success, failure with output, and failure without output. They were not compiled during the concurrent managed builds.

The earlier Note descriptor emitter did compile `semio-framework-job-failure` from captured source e454 and completed its emitter binary, as recorded in `note-stock-handoff.err`. That snapshot path was unavailable for a byte comparison; its successful artifact does not establish the bytes of this later live projection.
