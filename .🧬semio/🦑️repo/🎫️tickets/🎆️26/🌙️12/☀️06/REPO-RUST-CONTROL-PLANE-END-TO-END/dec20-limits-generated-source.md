# Repo Limits Authored Closure With Generated Files Pending

The TypeScript limits command silently dropped a Rust library containing a valid literal `OUT_DIR` include. It provided a manifest directory and a generated-token observer to the authoritative authored source reader, but omitted the separate compiler-generated obligation callback. The reader refused the missing obligation sink. The caller caught the refusal and selected a smaller readable executable. Native limits dropped the same library because its advisory source walker only parsed physical file and manifest-directory include bases.

The two read-only measurement paths now retain the authored library closure when the include has a valid literal `OUT_DIR` relative path. The native walker validates the bounded ASCII path and never opens it. TypeScript uses the existing compiler-generated obligation port and discards the obligation only for authored measurement. A missing physical source, a generated path that escapes its output directory, or an unsupported macro expansion still prevents that entry from entering the report. The early Cargo admission callers explicitly retain their former behavior. Physical reads, cfg selection, cancellation, and compiler dep-info qualification keep their existing responsibilities. Generated Rust lines and data are outside the authored source count until the compiler qualifies them.

## Source and dependency audit

The no-build probe in `20261220T063017730Z-51830-as8gt9` called the production `readRustSourceClosureV1` with release cfg and recorded compiler-generated obligations. It reproduced the retained macOS CLI source refusal exactly at 18,714 active lines on cut `7a9687fae1d6`. The current checkout at the time of this scan measured the following authored closures.

| Crate | macOS arm64 | Linux x64 | Windows x64 | Applicable release line ceiling |
| --- | ---: | ---: | ---: | ---: |
| `semio-framework-repo-cli` | 16,121 | 16,064 | 16,105 | 18,500 |
| `semio-framework-repo-serve-command` | 2,592 | 2,618 | 2,766 | 3,600 |

The CLI had ten deferred output references, including two Rust sources. The serve crate had zero. The static audit resolved all eleven external aliases, declaration and lock entries, and all explicit recursive module and include paths. The project symbols used by the split had public definitions and exports in their producers. The neutral disposable native supervisor test computes its executable filter from its module path and does not rely on the former CLI module mount. These checks do not replace a Rust compiler result.

The TypeScript limits library probe originally returned a 291-line executable in place of the CLI library. The post-fix observation in `20261220T063507862Z-57235-zu62bs` returned the complete authored library closure, 18,714 lines for the frozen cut and 16,124 for the later live checkout. The generic advisory boundary still reports the repository default 4,000. The release accepts an exact authorized library ceiling of 18,500 matched by manifest, package, target and kind. Applying unit-specific thresholds to the advisory report is a separate policy-parity issue.

## Regression and coverage

The [neutral fixture](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⌨️command/🧪️tests/generated-closure.json) includes a larger library, a small executable, direct Rust/data includes and a decoy output. SQLite independently counted eight authored lines across the library and its mounted module. The regression initially failed with a missing crate row. It passed after the repair with the expected over-budget library, no reads from the output directory, refusals for the negative inputs, unchanged early Cargo behavior and cancellation during authored reading. The same fixture checks native command output when a qualified `SEMIO_NATIVE_LIMITS_CLI` and fixture directory are provided. No matching native binary was available in this read-only verification, so its native branch remains pending.

The focused limits command test file passed its applicable regression. Nine tests requiring prebuilt native executables were skipped. No Cargo, installer, or Dashboard was started.
