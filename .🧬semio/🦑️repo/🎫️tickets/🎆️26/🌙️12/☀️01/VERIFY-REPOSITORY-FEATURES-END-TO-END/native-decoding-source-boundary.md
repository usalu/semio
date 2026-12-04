# Native decoding source boundary

The native decoding test closure exceeded its 262,144-byte admission limit. The reusable typed recipient retirement cursor now lives in the lower retirement-recipient package, while the concrete native recipient readiness check remains with its private fields. The public allocation unwind cases are mounted in the native-decoding companion test package; the depth-manipulating case remains internal. The original effect test bank owns the shared Work and allocation authority fixtures.

The latest `repo limits` measurements are 259,763 bytes for the native decoding test closure and 229,232 bytes for the companion test closure. The testing effect bank has no near or over limits. All 184 workspace lockfiles containing native decoding were updated for the new package.

The remaining 2,381-byte margin is small if the native decoding closure grows further. Native verification is recorded below.

## Managed Native Verification

Snapshot `f2b22408e338`: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path 🧰️framework/Cargo.toml -p semio-framework-value-native-decoding-tests --test native-allocation-unwind` compiled the new recipient package and native decoding library, then passed all four mounted public unwind cases. The native-decoding library was compiled as a dependency; its private `cfg(test)` tests were not run by this target.
