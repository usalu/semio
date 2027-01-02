# Texture decode retry in the React world renderer

A transient `createImageBitmap` rejection left a visible material error without a retry action. The shared image cache also retained the failed entry while another viewport held a lease, so rebuilding the visual alone could not recover it.

The status pane now offers the existing localized Retry action for failed texture decoding as well as cancelled texture work. A manual retry replaces the failed cache entry with a fresh decoding attempt while retaining the old entry until its viewport leases are released. Other material faults do not acquire a retry action. The visual owner still guards retry against stale surfaces.

The language-neutral `retry-texture.json` fixture covers English and German labels. The mounted React test injects one failed decode, clicks Retry, and checks that the new bitmap reaches the material. The image-store test keeps a second viewport lease on the failed entry while the first retries and checks disposal. Both tests failed before the implementation.

Validation: focused Vitest run `20270101T055123801Z-3462-upk6ws` passed 12 tests in two files. Existing Bun image-store, texture-extension, and progressive-fallback tests passed 12 tests in run `20270101T055012549Z-3956-i19ckt`. These tests do not establish GPU pixel output; a separate packed Pages regression is being coordinated.

## Packed Pages verification hook

The textured-strokes scenario now rejects exactly one preview bitmap decode matching its validated PNG bytes and the renderer's no-premultiplication/no-colour-conversion options. It activates the accessible Retry button with Enter, waits for the failure to clear, restores the browser decoder and keeps the existing rendered-stroke and unchanged GLB assertions. The probe's isolated test passed, including concurrent equal decodes, unrelated bytes and options, and restoration (`20270101T055258763Z-40191-iydsbr`). Its PNG comes from the existing language-neutral stroke fixture rendered by sharp. The fixture's GLB validation and strict TypeScript for the complete smoke passed (`20270101T055055276Z-62724-ojs4i0`, `20270101T055258764Z-40192-7iqqz4`). The packed browser scenario still requires the candidate.
