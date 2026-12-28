# Process identity front-door mismatch

Run 20261227T011454176Z-80431-bv447k reproduced the missing processTableStartV1 export from identity/🟦️.ts. The termination module imports it there, while identity/🟨️.mjs already re-exports the existing ⚓️boot-anchor/🟨️.mjs implementation. Added the matching one-line TypeScript re-export without changing the concurrent boot-session edits.

The next light invocation, 20261227T011510970Z-81040-0pa2f8, exposed a second inconsistent source contract: boot-anchor/🟨️.mjs eagerly reads schema.definitions.LinuxBootAnchor.const, which is absent from the live identity schema. The live Rust identity source has different boot anchoring. The front door remains broken; no schema values or boot identity behavior were invented, and no reinstall or service change was attempted. The sources need a coherent recovery of that peer change before this route can run.

The partial TypeScript re-export was subsequently removed at the coordinator’s request because the missing schema makes its eager import unsafe. Existing peer edits were preserved; the original missing-export failure remains unresolved.
