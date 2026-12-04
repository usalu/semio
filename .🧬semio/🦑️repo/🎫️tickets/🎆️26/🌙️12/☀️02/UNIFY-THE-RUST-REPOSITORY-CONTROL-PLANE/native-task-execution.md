# Native Repo Task Execution

Ordinary Semio tasks with a literal `repo ./script.ts …` command now launch the same native Repo gate directly. This form is already authored by targets such as the component deployment contract check. Rust carries the verified gate path into the build process. Under the scheduler’s existing task scope, the executor checks that the original shell lookup would select the same physical executable and that the script resolves to a regular file inside the admitted checkout. It sends fixed and forwarded arguments as literal argv.

The existing scheduler keeps dependency order, capacity, task ownership, output capture, caching, store receipts and cancellation. The native gate uses its registered runtime and workspace namespace. The original shell handles compound scripts, shell syntax, delegated scopes, and tasks whose standard lookup selects another executable. The executor selects the route before starting one child and reports that child’s exit through the same scheduler path.

## Verification

The shared command vectors passed the schema, native-route parser and Bun shell oracle with 38 assertions. Existing executor tests passed 21 assertions over literal arguments, exit and spawn failures, scoped revocation and grandchild cancellation.

The staged macOS Rust and retained Go frontends passed all 129 assertions in 25.45 seconds, including retirement of the private graph and leases. They ran the isolated source tasks against the same admitted graph and physical script observations. The recorded task sequence matched in both implementations, with the dependency before the selected task and each body running once. The task received the original grant and preserved its working directory, task environment, literal forwarded arguments, and both output streams. A body exit of 37 produced the established public failure exit 1 and diagnostic. A caller SIGINT produced exit 130 and stopped the running body and its grandchild. Native profiles identified the direct route in each native execution case, including cancellation. The process proof used the declared directory-partition adapter and an admitted 768 MiB capacity grant. [Public process fixture](verify-public-input-fixture.ts)

## Generated Rust compiler units

The authored manifest census found 4,133 script targets and 10 no-op targets. The scheduler completes no-op tasks without spawning a child. Rust compilation adds generated unit tasks to the admitted graph. Each generated unit already has a closed command with its sealed compiler entry, content-addressed descriptor and unit ID.

The generator keeps its existing command bytes and action identity. The direct route checks the generated project, target, descriptor directory, mode, output and unit digest under the same scheduler scope. It passes the closed argv to the native gate. The existing compiler owner keeps the descriptor and predecessor readers, CPU grant, source validation, output reservation and publication. The command vectors and task binding checks passed 66 assertions, including the actual Bun shell oracle.

The public selected-graph attempt reached source admission and exercised the existing effective-profile refusal. The compiler adapter already refuses path trimming, which the repository Cargo profile policy declares. Its bounded Cargo fallback remains in place for those targets. The isolated compiler launch proof uses the existing private compiler fixture producer with the actual pinned toolchain, an untrimmed crate profile and a published graph holding the original descriptor lease.

The private compiler fixture produced its content-addressed descriptor and confirmed the native public frontend spawned the typed compiler route. The sealed child then exposed a missing process-local runtime-helper provider while opening storage. The common compiler-unit action now establishes that provider from the original invocation's code root and descriptor resource control before opening storage. Both launchers and the direct unit command use that action.

The repaired prototype invocation captured the helper in 77 ms and reached the pinned compiler workspace. It remained inside storage or lease settlement until the fixture's 100-second deadline. Its own process tree reported cancellation and released its leases. The release fixture exercises the finite writer outside prototype's retained compiler-state path. Pinned Cargo's actual release unit graph reported object trimming with the default profile and an empty trim policy with the fixture's explicit `trim-paths=[]`.

The admitted release fixture passed 20 assertions in 12.81 seconds on macOS with a 1,536 MiB grant. The native public frontend ran the generated unit through the typed route and published a new `libselected_native_probe.rlib` before the retained Go and TypeScript frontend ran. Both returned exit 0. The archive header, compiled symbol, byte length and SHA-256 matched the owned receipt. The retained frontend reused the same verified artifact through the established shell path. The private repository and leases retired at 14.32 seconds.

## Installed generation verification

Run from the checkout root on macOS with the same short private volume used by the fixture. The executable variables let the same tests exercise a staged or installed pair.

```sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/UNIFY-THE-RUST-REPOSITORY-CONTROL-PLANE"
proof=/Volumes/semio-input-proof
test -d "$proof" || SEMIO_PROOF_MOUNT="$T/mount-input-state.sh" repo tools exec --light python -- -c 'import os, subprocess; subprocess.run(["/bin/bash", os.environ["SEMIO_PROOF_MOUNT"]], check=True)'
native=$(repo tools exec --light python -- -c 'from pathlib import Path; import shutil; print(Path(shutil.which("repo")).resolve())')
companion=${SEMIO_PROOF_RETAINED_REPO:-"$HOME/.local/share/semio/repo/g/67ca90c68f5cb6bcca3403c6751054ebabc71eb757331324fbb5cf43dfa612eb/repo-build"}
test -x "$companion"
export SEMIO_PROOF_NATIVE_REPO="$native" SEMIO_PROOF_RETAINED_REPO="$companion"
export SEMIO_NATIVE_STORAGE_BACKEND=directory-partition
export SEMIO_PRIVATE_REPOSITORY_PARENT="$proof" SEMIO_TEST_ARTIFACT_DIR="$proof" SEMIO_TEST_SANDBOX="$proof"
repo --lang=en capacity run --memory=768 -- repo tools exec --light bun -- test "$T/verify-public-input-fixture.ts"
SEMIO_PROOF_COMPILER_UNIT=1 repo --lang=en capacity run --memory=1536 -- repo tools exec --light bun -- test --test-name-pattern 'selected Rust compiler unit' "$T/verify-public-input-fixture.ts"
```

The stable macOS PATH launcher subsequently ran the same admitted task fixture with the installed generation’s retained companion. The full public case passed in 23.94 seconds, including actual task output, exit and process-tree cancellation.
