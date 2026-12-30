# PDF image lift: proposed owned-byte handoff (ticket draft)

This is a proposal only. The current source reference lifter makes an owned contiguous copy at `🔨️modules/⬇️lift/🪟️resources-and-fonts/🦀️.rs:274` using `data.to_vec_owner()`, lends it as a slice to `🔨️modules/🖼️images/🦀️.rs:29`, then in the non-codec, non-artifact case clones that slice into another Vec at line 65. `admit_packed_samples` at 196–198 validates length and returns its input Vec unmodified. Thus when this exact path produces Samples, transferring the first Vec removes one full transient byte copy per image. It does **not** eliminate the independent image-role clone at `resources-and-fonts/🦀️.rs:275`, nor the original COS stream, nor prove the R5 warning falls.

The only `lift_image(` callsites found in the current PDF 1.7 source and framework modules are the reference resource call at line 274 and the recursive referenced-parameters call in `images/🦀️.rs:35`; the function definition is the third textual hit. No functions or direct callers named `lift_jpeg` or `lift_flate` were found in that source search: JPEG/DCT and Flate are branches of this common `lift_image` path. `🖋️content/🦀️.rs:486` is a separate inline-image producer that calls `admit_packed_samples` directly and should not be silently changed by this XObject handoff. A wider workspace/type-check is still required before asserting there are no external crate callers.

## Proposed exact edits, not applied

1. In `images/🦀️.rs:29`, change the input argument from `data: &[u8]` to `data: Vec<u8>`. Keep the dictionary and filters borrowed. The caller owns its `to_vec_owner()` temporary; the original `PdfObject` / source graph stays borrowed and intact.
2. In the referenced-parameter branch (lines 30–35), pass `&data` where `stream_bytes` takes a slice. After `materialize_referenced_stream` yields its new `PdfStreamBytes`, recurse with `data.to_vec_owner()` by value, not a reference to a temporary. The original input Vec is retired normally; no ownership of original source pages is transferred. Preserve the same decoded dictionary/filter values, validation and error propagation.
3. In the image-codec branch (line 64), borrow `&data` for `stream_bytes` and preserve `NativePdfArtifactResources::admit` and its failure semantics. JPEG/DCT, JPX, CCITT and JBIG2 remain artifact bodies, and no claim is made that their additional copies vanish.
4. In the no-image-codec branch (line 65), call `sampled_artifact_reference(dict, &data, filters)?`; if it returns None, pass `data` directly to `admit_packed_samples(width,height,components,depth,data)?`. Do not bypass geometry/length validation or change identity/hash input. On a returned artifact reference, the owned Vec drops as before.
5. In `resources-and-fonts/🦀️.rs:274`, pass `data.to_vec_owner()` by value. Keep the existing admission-error handling, role creation and typed image publication. Those consumers need the source graph to remain available, but this call does not need to retain the particular temporary Vec after the call. The recursive materialization caller likewise transfers its newly made temporary. Other source owners, codec admissions and direct inline-content callers retain their own borrowing contracts.

Sketch of the critical branch (illustrative, requires actual Rust compilation):

```rust
let reference = sampled_artifact_reference(dict, &data, filters)?;
image.body = if let Some(reference) = reference {
    PdfImageBody::Artifact { reference }
} else {
    PdfImageBody::Samples {
        packed: admit_packed_samples(image.width, image.height, image.components(), image.depth(), data)?,
    }
};
```

The existing `cold_form` quote counts a conservative image allowance; do not reduce it until actual per-owner accounting demonstrates the new bound. The move of the temporary does not grant permission to share mutable image bodies, change failure cleanup, skip allocation charges, or relax release/cancellation. The source stream may itself be shared, so the first contiguous copy remains necessary under this proposal. For invalid dimensions/sample length, the same validator and error must run and the moved Vec must be safely retired; referenced-parameters recursion and image-codec branches need distinct tests.

Before product work, create a neutral fixture with distinct nonempty sample bytes and test the reference XObject lift with ICCBased plus a direct DeviceRGB case, valid and malformed lengths, empty/large and referenced-parameter cases, and JPEG/Flate artifact routing. In a native unit using `HeapWitness`, bracket the same lifted image with independent requested/released counts and verify one less full-size temporary, not merely equal output. Compare the resulting snapshot/roles, save/reopen with independent PyMuPDF and pypdf, and include cancellation/paid retirement and native-source identity. Run the exact large journey separately to observe whether the fallback executes and whether its peak changes. No product file or build was changed for this draft.

## Executable draft and independent vectors

`image-handoff-draft.cjs --check --parse`, run through `repo tools exec --light node`, verifies unique current anchors and the expected two target-owner callsites, emits only `🗑️generated/image-handoff-draft.patch`, and parses the two changed functions using the installed tree-sitter Rust grammar. The check and parse passed. This is syntax validation, not Rust type-checking or a production patch; a workspace-wide caller scan and full compile are still required.

`image-handoff-vectors.json` and `image-handoff-oracle.py` create a tiny two-image PDF in `🗑️generated` from independent PyMuPDF pixels and JPEG encoding. pypdf strict reading verifies exact Flate sample bytes and DCT encoded bytes and dimensions; PyMuPDF renders the file and rejects one-byte-short packed samples. The oracle passed via the existing isolated Python environment. It checks neutral format behavior, not the draft’s execution, ownership, paid retirement or allocation savings. No browser or compiler build ran; a rustfmt version query was cancelled while waiting on capacity.
