# Cargo Continuation Runtime Audit

The unit cache launcher defaults its sealed wrapper, wrapper generation and collector process to `process.execPath` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts:37,83,135,168`. `💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts:145` calls its wrapper without a runtime, and `🏗️compiler/🛤️lane/🟦️.ts:51` calls its environment builder without a runtime. The Rust agent confirmed its active fix includes these defaults, the collector and the wrapper runtime identity.

Inside the launched unit-cache process, build-script shims and fleet uploads use `process.execPath`. Once the owner has launched the unit cache in Bun, that executable is Bun; this inspection did not establish a second wrong-runtime boundary there. The native-volume event helper explicitly chooses `bun` for a non-Bun parent in `📦️artifacts/🏗️native-build/💾️storage/📤️publication/📚️witness/🍎️events/🍞️bun/🟦️.ts:12`.

No additional definite downstream Node-to-Bun runtime mismatch was found within the inspected owned native-build and unit-cache continuation. This was static inspection only; no build or entry proof was run.
