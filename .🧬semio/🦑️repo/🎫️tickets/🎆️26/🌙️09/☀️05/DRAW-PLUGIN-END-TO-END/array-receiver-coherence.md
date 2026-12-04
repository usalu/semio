# Fixed Array Receiver Coherence

The tuple receiver owns heterogeneous Rust tuples. The fixed-array receiver owns homogeneous `[T; N]` values and already has a fixture-driven law for empty, three-element, and large sequences. Both receivers read the same sequence length and children from the source. The redundant tuple-to-array mapping overlapped the generic fixed-array implementation for lengths 2, 3, and 4 and caused the observed Rust coherence and receiver-construction errors.

The array schema and fixture now also declare two- and four-element cases, and the existing public receiving law exercises them through `NativeReceive`. The fixture constants were checked against the schema, and AJV 2020 independently validated the fixture. Native compilation and execution remain pending coordination with the active build.

A subsequent concurrent edit retained tuple-to-array `NativeReceiveMap` implementations without adding `NativeReceive` implementations; the generic `[T; N]` receiver remains the sole owner of array decoding. The array work law now selects fixture rows by count, including the 4097-element `allTrue` row. AJV and a fixture lookup check passed; no native compilation was started in this investigation.

The managed native work law passed on snapshot `17d12e449b3b`: one passed, zero failed, 15 filtered, 2.02 seconds of test time, and terminal exit 0. The snapshot contains the corrected array receiver and test for all declared sizes. Its tuple file predates the live tuple-to-array `NativeReceiveMap` declarations. Current Rust compilation and the tuple mapping unit checks remain separate evidence. I started a fresh registered Draw TypeScript run to exercise the live dependency graph through the framework generator.
