# PSD pixel Multiply and Screen interoperability audit

This is a read-only source assessment. The mounted editable route cannot currently round-trip either mode: it deliberately refuses non-normal blend keys before producing editable layers. No source was changed and no compile, browser, or independent image comparison was run.

## Wire and rendering

The PSD schema at ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs maps Multiply to the four bytes `mul ` and Screen to `scrn` (line 114 onward). The Raster layer model names them `multiply` and `screen` and maps each to the corresponding CompositeBlend (🧬️schema/📐️layer-model/🦀️.rs, lines 199–229). The shared pixel compositor implements per-channel multiply as back × front and screen as back + front − back × front, with source-over alpha (🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🦀️.rs, lines 110–138). Formula inspection alone does not establish exact Photoshop appearance across color profiles, alpha values and rounding.

The staged layered Save path projects each Raster pixel layer through `pixel_layer_projection`; its PSD blend is `PsdBlend::from_name(blend_mode.name())` (Raster 🚪️io/🏭️format-bridges/🥞️psd/📤️export/🦀️.rs, line 70), and staged records use that projection. This covers the two named pixel modes at the typed record seam. Group export separately permits only normal, and the single-layer plane helper has stricter requirements; neither should be silently broadened as part of this pixel-mode case.

## Actual editable Open blocker and bounded seam

The validated document's semantic cursor rejects any layer record whose blend key is not `norm` (stdio PSD 🚪️io/📥️decode/🧭️admission/🌳️document/🖼️pixels/✅️semantics/🦀️.rs, line 96). Its PsdSemanticLayer stores no blend value (line 24). The paid Raster layer owner reads that event but creates every pixel with RasterBlendMode::Normal (Raster 🚪️io/🏭️format-bridges/🥞️psd/🌳️layers/🦀️.rs, lines 194–225 and 261–264). The older full-document bridge can map a PsdBlend by name, but it does not establish that the normal mounted Open follows that path.

A coherent change would validate only `norm`, `mul `, and `scrn` for pixel records, keep group and divider validation normal, carry a compact typed value on PsdSemanticLayer, and map it in RasterPsdLayerWork to the matching RasterBlendMode. Since section kind is discovered after the initial record, admission must defer or repeat the kind-dependent decision; accepting those keys blindly at the initial check would also admit unsupported group blends. Existing paid demand calculations using size_of::<PsdSemanticLayer>() and RasterLayerNode would adapt to field size, but every owner, grant and cancellation boundary must be rechecked. The current report of 410 bytes of bridge headroom does not prove that the necessary source changes fit; no current limits measurement was run here.

## Independent and mounted proof design

A small neutral fixture should contain an opaque RGB backdrop and distinct opaque RGB source pixels in both modes, plus controlled alpha cases after verifying the color and rounding contract. Generate the expected composite independently with Sharp/libvips raw RGBA composition using its multiply and screen modes, then compare the Raster rendered pixels with an explicitly documented tolerance if independent rounding differs. Independently parse the saved PSD records to assert the exact four-byte blend keys; image output alone cannot establish that the editable modes survive. Add a mounted normal Open → inspect model mode and pixels → natural Save → independently inspect keys → reopen → inspect mode and pixels case. Existing site/raster-psd-mounted-gate.ts already exercises the normal Open, natural Save, independent Python decode and reopen path, but its present fixture does not establish either blend mode. Sharp comparison and Photoshop color-management equivalence remain unverified until run with a pinned fixture.

## Implementation update

The semantic event now carries a typed Normal/Multiply/Screen pixel mode. The cursor rejects any other pixel mode and continues to require normal folder and divider records after their section kinds are known. RasterPsdLayerWork maps that event to the native layer without changing opacity or mask construction. The semantic regression exercises both accepted pixel keys, unsupported pixel refusal and folder-key refusal.

The mounted PSD gate now authors two opaque one-pixel documents, uses Sharp against psd-pixel-blend.json as its independent rendered oracle, exercises normal Open, natural Save and reopen, and inspects the saved record keys. This gate has not yet been run. The separate Sharp check passed via repo tools exec --light bun, run 20261231T202245303Z-61418-irr0oi. A focused semantic test and gate typecheck were submitted and are pending; no browser proof is claimed.

Repo limits reported zero over on the two touched source files; Raster PSD bridge measured 261,949/262,144 physical source bytes and 3,979/4,000 active lines. The result is a tight budget, not evidence of compilation.

At the latest capacity sample the focused semantic test and typecheck remained queued. The semantic test source received an additional unsupported-key assertion after the request was submitted, so any eventual receipt must be checked for its captured source revision before treating that assertion as verified.
The gate also received the saved-record parsing assertion after typecheck submission; its eventual receipt likewise needs source-revision verification.

The requested focused semantic test and gate typecheck each timed out at the repo tool boundary after 300 seconds without a verdict. They are not passing results.
