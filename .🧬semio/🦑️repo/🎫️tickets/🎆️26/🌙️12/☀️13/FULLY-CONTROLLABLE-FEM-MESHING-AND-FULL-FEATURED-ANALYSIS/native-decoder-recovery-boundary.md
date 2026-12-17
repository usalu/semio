# Native Decoder Recovery Boundary

The missing `with_retirement` methods were not deleted: the implementation moved to the `NativeDecodeWithRetirement` trait, which the decoder and continuation no longer imported or re-exported. The frame source remains present, but the `cancel_unstarted_recovery` entry point expected by the decoder and neutral tests was absent.

Restored the public trait boundary and the frame-owned recovery method. It recovers the original pending grant before cancellation; cancels only granted, unallocated unstarted, or unstarted allocation frontiers through their existing recipient/work and callback ladders; and leaves any started child or receipt untouched. The methods preserve the original frame and exact Source. Existing targeted tests include granted cancellation without invoking the producer and refusal to cancel a started child. Rustfmt parsed the edits; integrated Cargo compilation and those tests remain pending.
