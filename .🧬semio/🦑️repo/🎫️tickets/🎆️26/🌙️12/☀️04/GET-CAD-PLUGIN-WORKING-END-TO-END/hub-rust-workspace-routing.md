# Hub Rust Workspace Routing

The dry run of `repo test-file 🌎️hub/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/📐️cad-convergence-laws/🦀️.rs` selected the correct package manifest but emitted `test -p semio-hub-open-plan-laws --lib` without it. The native Cargo binder uses `📋️build-owners.json` for package-to-manifest lookup, and that index has no matching owner; Cargo therefore searched the root workspace and failed with package not found.

The TypeScript and native test-file selectors now include the selected package's `--manifest-path` in their commands. The independent Python oracle and direct native vectors use the same contract; TypeScript and native workspace tests assert the binding. Targeted runner verification was requested through `repo test-file` and is waiting for host memory. This routing change does not establish a Hub test verdict.

The targeted runner test timed out after 300 seconds before a test verdict while awaiting host capacity. The original dry-run evidence predates the fix; a fresh route test and a rebuilt native runner dry-run remain required.

The routing suite subsequently passed 19 tests and 425 assertions on snapshot `100736ba5eab`, including the independent Python oracle and updated dry-run assertion. One unrelated unit-cache schema changed during that run. Bun was 1.4.2; the exact interpreter used by the test was not printed. A separate `repo tools exec --light python -- -c 'import sys; print(sys.executable)'` resolved `/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14`; this probe alone does not establish the test process's binding. Native Rust selector compilation and the Hub test remain unverified.
