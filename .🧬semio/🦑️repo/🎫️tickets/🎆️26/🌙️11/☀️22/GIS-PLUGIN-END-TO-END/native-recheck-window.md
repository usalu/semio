# Native Recheck Window

The current image protocol no longer declares a recheck window or its maximum. The repository command custody and Cargo helper invoke the recheck scope with its default, so the former undefined default failed before either body ran. The scope now defaults to strict zero and refuses nonzero requests; it does not cache physical checks without an authored bound.

A direct live check passed for two full verifications in the same tick, rejection of a positive window and unchanged propagation of the original failure. The focused roster test runner did not complete and was stopped. The native retry log says its nested dependencies command used sealed snapshot `1a919783274d` rather than the changed live source, explaining why it still produced the old failure.
