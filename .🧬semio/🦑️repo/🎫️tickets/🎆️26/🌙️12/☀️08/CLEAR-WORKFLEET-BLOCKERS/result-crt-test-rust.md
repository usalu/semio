# repo test-rust: crates outside the root workspace, empty runs, registration lint

## Findings (static, no cargo run: the host is frozen for flight 88)

- A static closure of the manifests (5,326 packages) shows the root workspace plus its path-dependency closure covers 1,357 packages and the declared excludes cover almost all of the rest; 57 packages are not resolvable by name: the 40-odd per-plugin mutation bridge crates, a few guests and a few stdio/fem engine crates. `semio-framework-replication` and the job crates are in the root closure, so the reported failures were not a missing workspace but the command's own contract: a bare name was always read as a test name, never as a crate, so `repo test-rust <crate>` could not run a crate and agents fell back to ad-hoc cargo.
- A filter that matched nothing was already a typed failure (`unmatched`, en/de); a bare name with no match was already `noMatch`.

## Change (written, not yet run)

- `build/test-rust/🟦️.ts` `testRustResolveV1`: a bare name that is no test but names a package or its library resolves to every test of that crate; a crate directory (path equal to a package directory) does the same; a crate without a listed test fails `noMatch` with scope `crate` in both languages, never green. `directoryOf` accepts the directory itself.
- `build/test-rust/⌨️command/🟦️.ts`: a directory argument finds its own Cargo workspace through the ancestors of `<dir>/Cargo.toml`, so crates outside the root workspace are testable by path.
- Tests first: four new resolution vectors in `🧪️tests/🔣️.json` (crate name, crate directory, empty crate by name, empty crate by directory) and the Python oracle `🧪️tests/🐍️.py` answers them independently; the existing vector test compares both.

## Not done

- The same zero-tests guard for `repo cargo test -p ...` (the cargo session postcondition) is untouched: it lives in the frozen repo-cli closure; plan: parse the `test result:` lines after a `test` verb and fail with an en/de reason when every binary ran zero tests.
- Registration lint: audit in `audit-test-registration.md` (Rust: 1,076 of 13,672 candidates unreachable); the lint itself is not written yet.
- Verification: run `bun test` on `🧪️tests/🟦️.ts` of test-rust after FLIGHT 88 LANDED.
