# Draw Launch Route Audit

The production component driver receives the linked component from its managed pass. Its model stage awaits that pass’s provenance and publishes the component model; its browser stage requires the actual model receipt, source list and transpilation. Factory publication additionally validates the held source cut or retained claim and exact membership roster. A standalone raw Cargo WASI output does not by itself provide the issued source/provenance authority consumed by this path.

The browser publisher separately checks that the actual component bytes match the model receipt, that the sources match its source-tree digest, and that the module descriptor and published cores match their receipts. No supported raw-artifact rebind was identified in these callers.

Remote execution exists for managed compilation units and browser transpile, optimize and probe stages. It resolves a scheduler endpoint plus content cache endpoint and instance, and falls back locally when offload is unavailable. These stage offloads still run inside the managed pass and do not replace the local compiler-store acquisition preceding source capture and publication. This audit did not establish an available external store, issued current-source receipt, or a runnable external host for this checkout.

Evidence: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` lines 120–137 and 167–174; `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts` lines 247–273 and 379–456; `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts` lines 110–111 and 173–213.
