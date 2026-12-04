# Native Locale Authority Research

The WGPU host stores its language in thread-local storage in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏛️host-base/🦀️.rs`. Only the wasm export publishes it. The shell resolver already uses explicit lock, then persisted preference, then host locale; absent all three it refuses boot. Native `run_native` constructs the winit event loop on the UI thread without publishing the locale.

The repository CLI has platform-backed language acquisition in `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🔖️version/🦀️.rs`: macOS preferred-language CoreFoundation API, Windows user locale API, and POSIX locale environment variables. These functions are private to the CLI. The corresponding language resolution protocol lives at `🧰️framework/🔨️modules/⚙️runtime/🗣️language/🟦️.ts` and respects preference order, normalizes locale subtags, and refuses when no supported language is named. The native repo runner passes ambient process environment, but never seeds host locale. Its CLI language is not necessarily the UI language.

A complete repair should extract the platform language port into a domain-neutral Rust host module, with a language-agnostic fixture exercised against an independent language implementation. Resolve a supported host language from explicit OS preferences and POSIX locale settings, without inventing a default. Publish the result on the actual winit UI thread before shell construction; leave the shell lock and stored-preference precedence unchanged. Test unsupported and neutral locales, preference lists, all precedence cases, and missing authority. Verify the packaged host independently of the repo runner on macOS, Windows, Linux and devcontainers. A runner-only seed cannot fix standalone native launches, and treating the repo CLI language as the UI host language would give a command-line override unintended authority.

## Implementation

The shared Rust language crate already existed. Its platform-language acquisition now owns the CLI system calls; the CLI imports that same function. The native winit host resolves the system and POSIX locale candidates on its UI thread and publishes the selected language to the existing host locale slot. The command-only SEMIO_LANGUAGE override is excluded. Shared protocol vectors exercise native host selection, and existing TypeScript tests compare those vectors with the Python oracle and platform Intl parser. Repo limits reports both changed manifests consistent with Cargo.lock. Targeted tests are subject to the repository edit-health and capacity gates.

## Verification

The repository language suite passed 38 tests, including the independent Python oracle and Intl locale parsing, with all eight inputs unchanged in the live tree. The repository limits check reported zero manifest or lockfile errors. The shared Rust test and native host compile check were submitted through repo Cargo and remain in build admission.

The shared Rust language crate unit tests passed 3/3, including the shared host-language vectors and exclusion of command-only language settings. The native host compile check remains in repository scheduler admission.

The duplicate host-winit check was cancelled to release memory for the integrated native build. It exited 130 and reported leases released. Its host-winit output and fingerprint directories were empty when stopped; the check did not establish a host-unit verdict. The repository reported 856 units total, with 79 local hits and 777 compiled during the interrupted run.
