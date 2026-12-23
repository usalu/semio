# Durable wasm-bindgen installation audit

The runtime receipt is not tied to a canonical pathname. runtimeWasmTransformationsV1 in 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🔎️verification/🕸️wasm/🟦️.ts:31 rehashes the absolute recorded path and line 34 checks exact version and arguments. That path must remain present with identical bytes.

resolveWasmBindgenBin in 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts:49 admits SEMIO_TOOL_WASM_BINDGEN when its version matches Cargo.lock; otherwise it searches Cargo home, managed Cargo home and PATH. wasm-pack requires the executable basename wasm-bindgen. Explicit selection admits an already durable installation but does not install or adopt bytes.

prepareDependencies in 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts:53 verifies the explicit or managed Cargo home first. If absent, it invokes fleetCargoToolV1 with cargo install --locked as fallback. Fleet setup in 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧰️setup/🟦️.ts:120 restores a matching signed fleet install and verifies it, or runs the supplied build and publishes its output. Line 174 keys that record by crate, version, compiler channel and host. No supported command or public adoption route for importing the existing prebuilt executable into managed Cargo home was found in the inspected paths. Fleet restore is conditional on an existing matching record and was not checked through network provisioning.

Binaryen uses a separate pinned archive download and atomic publication implementation, not a wasm-bindgen distribution route. No provisioning, queue mutation or compiler job was started during this audit.
