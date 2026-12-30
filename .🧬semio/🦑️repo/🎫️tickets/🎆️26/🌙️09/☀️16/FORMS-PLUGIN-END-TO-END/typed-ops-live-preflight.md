# Typed operations and Forms hub lock preflight

Frozen 2760 release failed typed-ops source admission at 14 files and 262562 bytes against 262144. Canonical source reader on live production wasm32-wasip2, panic=abort, no debug assertions measures 14 files and 257596 bytes; 2597 active lines without its sole declared artifact-app-testing feature, 2598 with it (20261229T184848824Z-26115-bdvedn). Both feature states fit, with 4548 bytes margin. The old frozen cut reproduces 262562 bytes for both. The failed owner plan was cleaned, so actual feature unification is not independently witnessed. Generated inputs are deferred.

Live default-feature related closures (20261229T184937245Z-28412-pan4tc): original-typing 2 files / 29197 bytes / 175 lines; typed-ops-child-turn 1 / 6472 / 55; docs-envelope 13 / 253847 / 2707. These are bounded samples, not a full Cargo admission.

repo limits on 🌎️hub/🧩️compositions/📋️forms/Cargo.toml reports original-typing -> semio-plugin-tool-machine absent from that workspace lock. Existing writer 20261229T184835278Z-25084-lzc28f is queued offline for exactly that manifest; wait for its terminal and repeat the scoped check. Scoped Forms artifact and hub root manifests reported zero rows, without proving all transitive locks. Shared Flow work remains active. No build, writer or edit was started.
