# Puzzle Cargo Linkage

Play run `20261212T192211684Z-51988-vcxvs3` reached stage 30 and its nested Puzzle WASM job could not import the eagerly registered guest IO helper: the helper referenced removed `runRepositoryCargoTestsV1`. The helper now uses the canonical `runNativeCargoTestsV1` after its existing exact workspace preparation. Its package, manifest and guest-io test selection, actor model environment, retained model cancellation signal, invocation deadline and post-test model recheck are preserved. The real Puzzle package script imports successfully in `20261212T195252360Z-85516-t3nqtw`.

The full Guest IO route builds and holds a prototype actor component and runs a bounded integration test; it was not started while the Play release is active. The import verification proves linkage, not execution of that full route.

A focused behavioral test of the actual Guest IO class with controlled ports passed in `20261212T195358602Z-86254-schjjp` (7 assertions). It verifies preparation/build/test/recheck order, package and guest test, retained model cancellation and actor paths, and original deadline.
