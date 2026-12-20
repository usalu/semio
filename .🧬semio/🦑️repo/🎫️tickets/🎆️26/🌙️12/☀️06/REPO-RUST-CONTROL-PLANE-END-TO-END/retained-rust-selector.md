# Rust Test Selection From Held Source

The planner now accepts a closed request with one retained source digest, one relative Cargo workspace manifest, one literal package, a library or named integration target, and one exact libtest filter. It checks the request against the worker-supplied held root, digest, and physical path resolver. Cargo metadata must describe that workspace. The package must be a unique workspace member, and the target must be unique, enabled for testing, and physically inside the held checkout. Package aliases, ambiguous or disabled targets, paths outside the checkout, and caller-supplied Cargo options are refused.

The plan contains a single Cargo test invocation with the selected manifest, package, target and filter, with Cargo offline and locked. Its arguments omit the local command's shared store and prototype configuration. The request names a source digest without carrying a worker pathname, and the core relies on its caller to hold and authenticate that source. Target metadata establishes eligibility for selection. Exact harness execution still requires terminal evidence from the owned child.

The planner is available in Rust and TypeScript. Fleet eligibility remains governed by the existing exclusion. A worker route still needs to connect metadata capture and the child process to the same authenticated retained grant, use the admitted platform and compiler with worker-local storage, observe the exact harness outcome, and return a bound terminal receipt while retaining the cut through cancellation.

## Verification

The standalone Bun test passed one test and 85 assertions. The 28 neutral vectors agreed with the Ajv schema and Python standard-library oracle for exact arguments and refusal reasons. The same vectors are wired into the native planner tests. Preinstalled rustfmt parsed the native planner, retained resolver, and Rust fixture. The Rust fixture was not compiled or executed, and no fleet request was dispatched. The scoped whitespace check passed.

The optional combined run with the older test-rust suite was blocked at module loading by readiness stage-quiet. Its TypeScript reads `schema.definitions.Policy.const` and that schema currently defines only `WaitingText`. The standalone retained test passed before the import failure.

```sh
SEMIO_REPO_SEAL=sealed SEMIO_REPO_SELF_REINSTALL=off repo --language=en tools exec --light bun -- test './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/🧪️tests/retained.test.ts'
```
