# Managed WFC Component Size Boundary

The lean wasm32-wasip2 component built successfully at 578,104,398 bytes. The descriptor refused it at the 536,870,912-byte limit. The existing recursive debug/name section stripper produced 250,192,139 bytes for the local browser stage.

The managed driver invokes `describeComponentModelV1` on the linked component. The model owner sends its exact `component.wasm` to `describeComponentStageV1`, whose cache hashes those bytes. The model receipt and published component also bind and copy those exact bytes. Browser materialization strips later, so that seam cannot resolve descriptor admission. Compact output must be generated before linked component identity and used consistently by describe, receipts, publication, and browser processing.

The native build admission already appends a single wasm linker thread to final targets. Its compiler configuration schema does not currently admit `link-arg=--strip-all`. A final-link flag may be a suitable upstream seam if independently verified to remove nested component names and preserve execution; do not assume the existing `--strip-debug` removes names.

The managed native-build `🧩️component-pass/🟦️.ts` `streamComponent` copies Cargo output into `.linked`, publishes that copy as staged output, then launches all declared stages. This is the concrete shared identity boundary. A transformation there requires domain-neutral ownership, bounded memory and cancellation, and cache/provenance binding.
