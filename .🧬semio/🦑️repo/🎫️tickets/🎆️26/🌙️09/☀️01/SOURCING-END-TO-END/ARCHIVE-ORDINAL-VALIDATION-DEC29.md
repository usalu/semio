# Archive member ordinal validation — December 29

The JavaScript archive codec uses unsigned LEB128 ordinals represented as numbers. The mounted exact archive comparison and the direct archive encoder previously accepted values outside the nonnegative safe integer range, which cannot make valid progress through the varint writer. The existing negative-ordinal regression was present but current source lacked its expected guard. The safe red tests reproduced invalid length admission and archive inspection before cancellation without invoking the unbounded write.

The shared archive owner now checks the same ordinal boundary for measurement, app-channel writing, persisted writing, both comparison paths and decoding. The channel writer validates ordinals before transferring any output. Cooperative comparison checks cancellation before evaluating archive metadata and uses numeric equality only after validating both ordinals.

The neutral JSON covers zero, a varint boundary, the largest exact integer, negative and fractional values, and the first out-of-range integer. Ajv provides the independent integer verdict and the Node Buffer oracle encodes the exact valid wire bytes. Both worker-wire suites and the archive codec suite passed, with 19 tests and 118 assertions. Browser-level archive replay coverage still depends on the native producer.
