# Browser Cargo Wrapper Overhead

In one live process sample, browser Cargo PID 28265 had approximately sixteen Bun children reporting 46–69 MiB RSS each. Their command lines invoke the sealed `⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts` with individual rustc arguments. Cargo creates a wrapper per unit; those waiting wrappers are not sixteen active compiler processes. RSS includes shared mappings and does not establish their aggregate private or physical memory. A later birth-checked physical/private measurement is needed before quantifying savings.

The component pass installs `compilerWrapperEnvironmentV1` in its Cargo child. When a cache root and wrapper are available, this chains the unit cache ahead of the admission scheduler and enables cache-hit broker replay, build-script handling and configured fleet offload. Replacing it with an admission-only wrapper would change these behaviors.

The observed native Cargo wrapper process was the repo executable. Its `⌨️cli/🧭️repo-cli/🦀️.rs` `compiler_wrapper` dispatches to `semio_framework_repo_compiler_scheduler::scheduler::main`; this establishes native scheduler reuse, not an equivalent native implementation of the unit cache. A safe performance proposal must first measure private footprint and then prove exact cache-key, source custody, offload, broker replay, cancellation, artifact and provenance parity before changing this live path. No process or build was changed.

## Native Footprint Measurement

Run `20261210T011959626Z-97305-3927w6` used the repository's existing Darwin `proc_pid_rusage` footprint port against direct children of the two owned Cargo processes. All 18 live browser unit-cache wrappers responded. Their aggregate kernel-charged footprint was 982.2 MiB, versus 1,262.2 MiB RSS, with individual footprints of 47.4–57.7 MiB. This measures the operating system's per-process charge in one sample. It does not measure isolated machine-wide savings if the processes were absent. Concurrent inspection showed one real browser Rust compiler and one native Stdio Rust compiler at a different sample.

The native Stdio Cargo sample had only one directly selected wrapper with 2.7 MiB kernel footprint. Its capability differs from the browser cache-wrapper path, so this is not a functional swap-in benchmark. The build framework investigation will preserve unit-key, hit/offload, cancellation and provenance behavior while reducing the number of high-cost waiting processes.

At `20261210T011902979Z-94712-m2wu9k` the browser pass was at 927 units and both compilation commands were active. The native renderer remained queued. There was still no acceptance verdict.
