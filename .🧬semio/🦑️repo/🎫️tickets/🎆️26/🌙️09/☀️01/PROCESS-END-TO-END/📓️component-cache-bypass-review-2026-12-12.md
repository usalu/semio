# Component cache bypass review

The existing option `SEMIO_UNIT_CACHE=off` disables the unit-cache compiler wrapper. In the native component pass, Cargo is spawned with `RUSTC_WRAPPER` set to the built scheduler, then `compilerWrapperEnvironmentV1` optionally overrides it with the cache wrapper. When the option is `off`, that helper returns an empty block, so the scheduler remains the wrapper and invokes rustc after broker admission. The existing replay test explicitly asserts this off selection. This is different from setting `RUSTC_WRAPPER` empty or invoking rustc directly, which would bypass the authoritative scheduler and is not appropriate.

The playground's component closure copies the process environment through `buildModeEnvironment`; the compiler ingress carries it to the driver's `store.environment`. The normal source admission, compiler storage custody, scheduler and broker, staged component provenance and receipt pipeline remain in place. The code review does not itself prove a successful complete component build and receipt under this option.

The option removes unit-cache local/remote restore, unit publication, wrapper compile-slot precheck and wrapper fleet offload; Cargo target artifacts and independent stage caching remain governed by their own normal validity checks. `SEMIO_UNIT_CACHE_REMOTE=off` disables only the remote tier and leaves the unit wrapper and precheck active. A replacement invocation can use the existing command form with `SEMIO_UNIT_CACHE=off` added to its environment, preserving the existing local-offload and token settings. Expect substantially more compilation if the warm target lacks reusable artifacts.

No commands, processes, mounts, or repository sources were changed.
