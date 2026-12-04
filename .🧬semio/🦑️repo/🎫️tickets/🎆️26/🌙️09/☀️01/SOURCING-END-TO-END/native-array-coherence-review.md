# Native Array Coherence Review

The earlier Sourcing build failed with E0119 for fixed arrays of lengths 2, 3, and 4 because tuple decoding generated NativeReceive implementations that overlapped the generic array implementation. The three Receiver::new errors appeared in the same removed macro.

The live tuple file now implements only NativeReceiveMap for these three tuple-to-array conversions. The array file retains one const-generic NativeReceive implementation and constructs NativeArrayReceiver directly. NativeArrayReceiver and NativeReceiveMap remain publicly re-exported.

The existing fixed_lengths_use_the_generic_array_receiver_and_preserve_tuple_mapping regression checks concrete receiver types for lengths 0, 2, 3, 4, and 5, plus tuple conversions for 2, 3, and 4. This inspection did not run the test; the main task owns the canonical build retry.
