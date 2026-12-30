# Native site Flow generation source check

Bounded read-only inspection while the native release builds found no concrete missing generation export or caller mismatch in the inspected live route. It does not replace actual runtime verification.

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🟦️.ts:33–35` derives managed inputs from the selected held session, selects registered tool owners, and supplies live generation collectors to distribution. `.../🌐️browser-tools/🟦️.ts:41–56` forwards publisher proofs through the producer scope. Flow's actual registered `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/🏗️build/📜️script.ts:11–23` exports `WasmScript.run(args,onPublished)` and passes it into `publishFlowBrowserPackage`. The publication owner `.../🌊️flow/🕸️wasm/🌐️browser/📦️publication/🟦️.ts:35–39,70–84` uses the Flow package request contract and forwards that callback while staging.

Evidence runs `20261228T171147417Z-63868-dr5bst`, `20261228T171216439Z-65236-il51eh`, `20261228T171137988Z-63567-bonrvy`. No source edit or build was made.
