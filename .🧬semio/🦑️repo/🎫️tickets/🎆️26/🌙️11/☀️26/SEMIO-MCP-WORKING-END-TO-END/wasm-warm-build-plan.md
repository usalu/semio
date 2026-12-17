# Warm component build order

The fleet build and the default launcher could not provision the current cache. The single local fallback compiles the actual `semio-hub-note-component` target for `wasm32-wasip2` with a ticket-local build directory, size optimization, and a single compiler job. The preceding unoptimized link exceeded the component decoder's one-million-function limit. The current compile has passed the WASI actor-context error, and the descriptor and live Note checks are queued after the link.

The [manifest estimate](wasm-estimate.mjs) follows the checked-in internal package dependencies and compares them with the current target's package directories. BIM has the largest apparent overlap with Note and the partially warmed target. The estimate found ten additional package directories for the stdio binary component, 51 for stdio text, 124 for GIS, and 175 for WFC. An existing package directory does not establish a valid current Cargo artifact, and feature and platform settings can change these counts. BIM is the next real model to try with this target.

The Hub lockfile was missing the document routes' new interpreter imports dependency. Adding the corresponding package edge still leaves the full workspace-wide locked metadata check unresolved. The local Note fallback compiled from a resolved graph before the later parallel edits.
